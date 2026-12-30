use std::time::{Duration, SystemTime, UNIX_EPOCH};

use opentelemetry::{
    KeyValue,
    metrics::{Counter, Gauge, Histogram, Meter},
};

use crate::{config::Config, observability::adapters::InstanceIdentity, telemetry::PollOutcome};

pub struct PollMetrics {
    duration: Histogram<f64>,
    polls: Counter<u64>,
    last_timestamp: Gauge<i64>,
}

impl PollMetrics {
    pub fn new(meter: &Meter) -> Self {
        let duration = meter
            .f64_histogram("pullix_poll_duration_seconds")
            .with_description("Duration of Pullix poll loop iterations in seconds.")
            .build();
        let polls = meter
            .u64_counter("pullix_polls_total")
            .with_description("Total number of Pullix poll loop iterations.")
            .build();
        let last_timestamp = meter
            .i64_gauge("pullix_last_poll_timestamp_seconds")
            .with_description("Unix timestamp in seconds of the last completed poll.")
            .build();

        Self {
            duration,
            polls,
            last_timestamp,
        }
    }

    pub fn record(&self, config: &Config, outcome: PollOutcome, duration: Duration) {
        let deployment_type = config.deployment_type_attribute();
        self.duration.record(
            duration.as_secs_f64(),
            std::slice::from_ref(&deployment_type),
        );
        self.polls.add(
            1,
            &[
                deployment_type.clone(),
                KeyValue::new("outcome", outcome.to_string()),
            ],
        );

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or_default();
        self.last_timestamp.record(now, &[deployment_type]);
    }
}
