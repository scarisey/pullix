use std::time::Duration;

use opentelemetry::{
    KeyValue,
    metrics::{Counter, Gauge, Histogram, Meter},
};

use crate::{
    config::Config,
    deploy::{DeploymentOutcome, DeploymentStage},
    git::Commit,
    observability::adapters::{DeploymentHistoryObservation, InstanceIdentity},
};

const UNKNOWN_ALIGNMENT: i64 = -1;

fn alignment_value(reference: Option<&Commit>, actual: Option<&Commit>) -> i64 {
    match (reference, actual) {
        (Some(reference), Some(actual)) => {
            if reference == actual {
                1
            } else {
                0
            }
        }
        _ => UNKNOWN_ALIGNMENT,
    }
}

pub struct DeploymentMetrics {
    success: Gauge<i64>,
    info: Gauge<i64>,
    aligned_main: Gauge<i64>,
    test_prod_aligned: Gauge<i64>,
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
            .with_description("Information about the last deployment for each stage.")
            .build();
        let aligned_main = meter
            .i64_gauge("pullix_deployment_aligned_main")
            .with_description(
                "Whether the last successful deployment for a stage matches main_commit (1 aligned, 0 not aligned, -1 unknown).",
            )
            .build();
        let test_prod_aligned = meter
            .i64_gauge("pullix_test_prod_aligned")
            .with_description(
                "Whether the last successful test and prod deployments are on the same commit (1 equal, 0 different, -1 unknown).",
            )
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
            aligned_main,
            test_prod_aligned,
            duration,
            failures,
        }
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

            if let Some(commit) = deployed.commit() {
                let info_labels = [
                    config.deployment_type_attribute(),
                    KeyValue::new("stage", stage.as_str()),
                    KeyValue::new("outcome", outcome.as_str()),
                    KeyValue::new("commit", commit.to_string()),
                ];
                self.info.record(1, &info_labels);
            }
        }
    }

    pub fn record_alignment(
        &self,
        config: &Config,
        main_commit: Option<&Commit>,
        history: &impl DeploymentHistoryObservation,
    ) {
        let deployment_type = config.deployment_type_attribute();
        let test_commit = history.last_successful_commit_for_stage(DeploymentStage::Test);
        let prod_commit = history.last_successful_commit_for_stage(DeploymentStage::Prod);

        for stage in DeploymentStage::ALL {
            let actual = match stage {
                DeploymentStage::Test => test_commit,
                DeploymentStage::Prod => prod_commit,
            };
            self.aligned_main.record(
                alignment_value(main_commit, actual),
                &[
                    deployment_type.clone(),
                    KeyValue::new("stage", stage.as_str()),
                ],
            );
        }

        self.test_prod_aligned.record(
            alignment_value(test_commit, prod_commit),
            &[deployment_type],
        );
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

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(value: &str) -> Commit {
        Commit::from(value)
    }

    #[test]
    fn alignment_value_covers_known_and_unknown_cases() {
        assert_eq!(
            alignment_value(Some(&commit("aaa")), Some(&commit("aaa"))),
            1
        );
        assert_eq!(
            alignment_value(Some(&commit("aaa")), Some(&commit("bbb"))),
            0
        );
        assert_eq!(alignment_value(Some(&commit("aaa")), None), -1);
        assert_eq!(alignment_value(None, Some(&commit("aaa"))), -1);
        assert_eq!(alignment_value(None, None), -1);
    }
}
