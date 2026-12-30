use std::time::Duration;

use opentelemetry::{
    KeyValue,
    metrics::{Counter, Gauge, Histogram, Meter},
};

use crate::{
    config::Config,
    deploy::{DeploymentOutcome, DeploymentStage},
    observability::adapters::{
        DeploymentHistoryObservation, DeploymentObservation, InstanceIdentity,
    },
};

pub struct DeploymentMetrics {
    success: Gauge<i64>,
    info: Gauge<i64>,
    duration: Histogram<f64>,
    failures: Counter<u64>,
}

impl DeploymentMetrics {
    pub fn new(meter: &Meter) -> Self {
        let success = meter
            .i64_gauge("pullix_deployment_success")
            .with_description(
                "Whether the last deployment for a stage succeeded (1) or failed (0).",
            )
            .build();
        let info = meter
            .i64_gauge("pullix_last_deployment_info")
            .with_description("Information about the last deployment.")
            .build();
        let duration = meter
            .f64_histogram("pullix_deployment_duration_seconds")
            .with_description("Duration of deployment attempts in seconds.")
            .build();
        let failures = meter
            .u64_counter("pullix_deployment_failures_total")
            .with_description("Total number of failed deployment attempts.")
            .build();

        Self {
            success,
            info,
            duration,
            failures,
        }
    }

    pub fn record_deployment(&self, config: &Config, deployed: &impl DeploymentObservation) {
        let Some(stage) = deployed.stage() else {
            return;
        };
        let Some(outcome) = deployed.outcome() else {
            return;
        };
        let Some(commit) = deployed.commit() else {
            return;
        };

        let labels = vec![
            config.deployment_type_attribute(),
            KeyValue::new("stage", stage.as_str()),
            KeyValue::new("outcome", outcome.as_str()),
            KeyValue::new("commit", commit.to_string()),
        ];
        self.info.record(1, &labels);
    }

    pub fn record_status(&self, config: &Config, history: &impl DeploymentHistoryObservation) {
        for stage in DeploymentStage::ALL {
            let Some(deployed) = history.last_for_stage(stage) else {
                continue;
            };
            let Some(outcome) = deployed.outcome() else {
                continue;
            };
            let value = if outcome == DeploymentOutcome::Success {
                1
            } else {
                0
            };
            let labels = [
                config.deployment_type_attribute(),
                KeyValue::new("stage", stage.as_str()),
            ];
            self.success.record(value, &labels);
        }
    }

    pub fn record_attempt(
        &self,
        config: &Config,
        stage: DeploymentStage,
        outcome: DeploymentOutcome,
        duration: Duration,
        failure_kind: Option<&'static str>,
    ) {
        let deployment_type = config.deployment_type_attribute();
        self.duration.record(
            duration.as_secs_f64(),
            &[
                deployment_type.clone(),
                KeyValue::new("stage", stage.as_str()),
                KeyValue::new("outcome", outcome.as_str()),
            ],
        );

        if outcome == DeploymentOutcome::Failure {
            self.failures.add(
                1,
                &[
                    deployment_type,
                    KeyValue::new("stage", stage.as_str()),
                    KeyValue::new("kind", failure_kind.unwrap_or("unknown")),
                ],
            );
        }
    }
}
