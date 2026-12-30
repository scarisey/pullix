use std::time::Duration;

use crate::{
    config::Config,
    deploy::{DeploymentOutcome, DeploymentStage, Deployments},
    git::{Commit, LatestCommits},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, derive_more::Display)]
pub enum PollOutcome {
    #[display("success")]
    Success,
    #[display("failure")]
    Failure,
}

/// Output port used by the application to emit observability data.
///
/// The core loop depends only on this trait; the OpenTelemetry implementation
/// lives in the observability adapter.
pub trait Telemetry {
    fn remote_state(&self, config: &Config, main_commit: &Commit, commits: &LatestCommits);

    fn deployment_status(&self, config: &Config, deployments: &Deployments);

    fn deployment_alignment(
        &self,
        config: &Config,
        main_commit: Option<&Commit>,
        deployments: &Deployments,
    );

    fn deployment_attempt(
        &self,
        config: &Config,
        stage: DeploymentStage,
        outcome: DeploymentOutcome,
        duration: Duration,
        failure_kind: Option<&'static str>,
    );

    fn poll(&self, config: &Config, outcome: PollOutcome, duration: Duration);

    fn flush(&self);
}

/// No-op telemetry implementation, useful in tests and when OTel is disabled.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopTelemetry;

impl Telemetry for NoopTelemetry {
    fn remote_state(&self, _config: &Config, _main_commit: &Commit, _commits: &LatestCommits) {}

    fn deployment_status(&self, _config: &Config, _deployments: &Deployments) {}

    fn deployment_alignment(
        &self,
        _config: &Config,
        _main_commit: Option<&Commit>,
        _deployments: &Deployments,
    ) {
    }

    fn deployment_attempt(
        &self,
        _config: &Config,
        _stage: DeploymentStage,
        _outcome: DeploymentOutcome,
        _duration: Duration,
        _failure_kind: Option<&'static str>,
    ) {
    }

    fn poll(&self, _config: &Config, _outcome: PollOutcome, _duration: Duration) {}

    fn flush(&self) {}
}
