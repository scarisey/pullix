use opentelemetry::{
    KeyValue,
    metrics::{Gauge, Meter},
};

use crate::{
    config::Config,
    git::Commit,
    observability::adapters::{InstanceIdentity, RemoteStateObservation},
};

pub struct RemoteStateMetrics {
    state: Gauge<i64>,
    distance: Gauge<i64>,
}

impl RemoteStateMetrics {
    pub fn new(meter: &Meter) -> Self {
        let state = meter
            .i64_gauge("pullix_remote_state")
            .with_description("Remote state of the tracked git repository.")
            .build();
        let distance = meter
            .i64_gauge("pullix_commit_distance")
            .with_description(
                "Signed commit distance between test and prod refs (positive means test ahead).",
            )
            .build();

        Self { state, distance }
    }

    pub fn record(
        &self,
        config: &Config,
        main_commit: &Commit,
        commits: &impl RemoteStateObservation,
    ) {
        let deployment_type = config.deployment_type_attribute();
        let labels = vec![
            KeyValue::new("main_commit", main_commit.to_string()),
            KeyValue::new(
                "prod_commit",
                commits
                    .prod_commit()
                    .map(ToString::to_string)
                    .unwrap_or_else(|| "unknown".to_string()),
            ),
            KeyValue::new(
                "test_commit",
                commits
                    .test_commit()
                    .map(ToString::to_string)
                    .unwrap_or_else(|| "unknown".to_string()),
            ),
            deployment_type.clone(),
        ];
        self.state.record(1, &labels);

        if let Some(distance) = commits.distance() {
            self.distance.record(distance as i64, &[deployment_type]);
        }
    }
}
