use std::time::Duration;

use anyhow::Result;
use opentelemetry::{KeyValue, global, trace::TracerProvider as _};
use opentelemetry_otlp::{SpanExporter, WithExportConfig};
use opentelemetry_sdk::{
    Resource,
    metrics::{PeriodicReader, SdkMeterProvider},
    trace::SdkTracerProvider,
};
use tracing_subscriber::{Registry, layer::SubscriberExt};

use crate::{
    config::Config,
    observability::{
        OtelTelemetry,
        adapters::InstanceIdentity,
        metrics::{DeploymentMetrics, PollMetrics, RemoteStateMetrics},
    },
};

pub struct TelemetryGuard {
    tracer_provider: Option<SdkTracerProvider>,
    meter_provider: Option<SdkMeterProvider>,
}

impl TelemetryGuard {
    fn new(tracer_provider: SdkTracerProvider, meter_provider: SdkMeterProvider) -> Self {
        Self {
            tracer_provider: Some(tracer_provider),
            meter_provider: Some(meter_provider),
        }
    }

    pub fn flush(&self) {
        if let Some(provider) = &self.meter_provider {
            let _ = provider.force_flush();
        }
        if let Some(provider) = &self.tracer_provider {
            let _ = provider.force_flush();
        }
    }
}

impl Drop for TelemetryGuard {
    fn drop(&mut self) {
        self.flush();
        if let Some(provider) = self.meter_provider.take() {
            let _ = provider.shutdown();
        }
        if let Some(provider) = self.tracer_provider.take() {
            let _ = provider.shutdown();
        }
    }
}

pub struct Observability {
    guard: TelemetryGuard,
    telemetry: OtelTelemetry,
}

impl Observability {
    pub fn telemetry(&self) -> &OtelTelemetry {
        &self.telemetry
    }

    pub fn flush(&self) {
        self.telemetry.force_flush();
        self.guard.flush();
    }
}

pub fn setup(config: &Config) -> Result<Option<Observability>> {
    let Some(endpoint) = config.otel_http_endpoint.as_ref() else {
        return Ok(None);
    };

    let resource = Resource::builder()
        .with_service_name("pullix")
        .with_attributes([
            KeyValue::new("host.name", config.host_name().to_owned()),
            KeyValue::new("service.instance.id", config.instance_id()),
            KeyValue::new("pullix.deployment.type", config.deployment_type().as_str()),
        ])
        .build();

    // Set up trace exporter
    let span_exporter = SpanExporter::builder()
        .with_http()
        .with_protocol(opentelemetry_otlp::Protocol::HttpBinary)
        .with_endpoint(format!("{}/v1/traces", endpoint))
        .build()?;
    let tracer_provider = SdkTracerProvider::builder()
        .with_simple_exporter(span_exporter)
        .with_resource(resource.clone())
        .build();

    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn"));

    let tracer = tracer_provider.tracer("pullix");
    let otel_traces_layer = tracing_opentelemetry::layer().with_tracer(tracer);
    let tracer_subscriber = Registry::default()
        .with(env_filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_thread_ids(true)
                .with_file(true)
                .with_line_number(true),
        )
        .with(Some(otel_traces_layer));
    tracing::subscriber::set_global_default(tracer_subscriber).expect("Unable to set tracer");

    // Initialize OTLP exporter using HTTP binary protocol
    let metric_exporter = opentelemetry_otlp::MetricExporter::builder()
        .with_http()
        .with_protocol(opentelemetry_otlp::Protocol::HttpBinary)
        .with_endpoint(format!("{}/v1/metrics", endpoint))
        .with_temporality(opentelemetry_sdk::metrics::Temporality::Cumulative)
        .build()?;
    let periodic_reader = PeriodicReader::builder(metric_exporter)
        .with_interval(Duration::from_secs(config.poll_interval_secs))
        .build();
    // Create a meter provider with the OTLP Metric exporter
    let meter_provider = SdkMeterProvider::builder()
        .with_reader(periodic_reader)
        .with_resource(resource)
        .build();
    global::set_meter_provider(meter_provider.clone());

    let meter = global::meter("pullix");
    let telemetry = OtelTelemetry::new(
        RemoteStateMetrics::new(&meter),
        DeploymentMetrics::new(&meter),
        PollMetrics::new(&meter),
        tracer_provider.clone(),
        meter_provider.clone(),
    );
    let guard = TelemetryGuard::new(tracer_provider, meter_provider);

    Ok(Some(Observability { guard, telemetry }))
}
