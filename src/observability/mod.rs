use std::time::Duration;

use opentelemetry_sdk::{metrics::SdkMeterProvider, trace::SdkTracerProvider};

use crate::{
    config::Config,
    deploy::{DeploymentOutcome, DeploymentStage, Deployments},
    git::{Commit, LatestCommits},
    telemetry::{PollOutcome, Telemetry},
};

pub mod adapters;
mod metrics;
mod setup;

pub use adapters::DeploymentType;
pub use setup::{Observability, TelemetryGuard, setup};

use metrics::{DeploymentMetrics, PollMetrics, RemoteStateMetrics};

pub struct OtelTelemetry {
    remote_state: RemoteStateMetrics,
    deployment: DeploymentMetrics,
    poll: PollMetrics,
    tracer_provider: SdkTracerProvider,
    meter_provider: SdkMeterProvider,
}

impl OtelTelemetry {
    pub fn new(
        remote_state: RemoteStateMetrics,
        deployment: DeploymentMetrics,
        poll: PollMetrics,
        tracer_provider: SdkTracerProvider,
        meter_provider: SdkMeterProvider,
    ) -> Self {
        Self {
            remote_state,
            deployment,
            poll,
            tracer_provider,
            meter_provider,
        }
    }

    pub fn force_flush(&self) {
        let _ = self.meter_provider.force_flush();
        let _ = self.tracer_provider.force_flush();
    }
}

impl Telemetry for OtelTelemetry {
    fn remote_state(&self, config: &Config, main_commit: &Commit, commits: &LatestCommits) {
        self.remote_state.record(config, main_commit, commits);
    }

    fn deployment_status(&self, config: &Config, deployments: &Deployments) {
        self.deployment.record_status(config, deployments);
    }

    fn deployment_alignment(
        &self,
        config: &Config,
        main_commit: Option<&Commit>,
        deployments: &Deployments,
    ) {
        self.deployment
            .record_alignment(config, main_commit, deployments);
    }

    fn deployment_attempt(
        &self,
        config: &Config,
        stage: DeploymentStage,
        outcome: DeploymentOutcome,
        duration: Duration,
        failure_kind: Option<&'static str>,
    ) {
        self.deployment
            .record_attempt(config, stage, outcome, duration, failure_kind);
    }

    fn poll(&self, config: &Config, outcome: PollOutcome, duration: Duration) {
        self.poll.record(config, outcome, duration);
    }

    fn flush(&self) {
        self.force_flush();
    }
}
