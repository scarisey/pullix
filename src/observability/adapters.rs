use opentelemetry::KeyValue;

use crate::{
    config::Config,
    deploy::{Deployed, DeploymentOutcome, DeploymentStage, Deployments},
    git::{Commit, LatestCommits},
    nix_commands::NixCommandError,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::Display)]
pub enum DeploymentType {
    HomeManager,
    NixOS,
}

impl DeploymentType {
    pub fn from_config(config: &Config) -> Self {
        if config.home_manager.is_some() {
            Self::HomeManager
        } else {
            Self::NixOS
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HomeManager => "HomeManager",
            Self::NixOS => "NixOS",
        }
    }
}

/// Adapter-side view of instance identity, implemented for the existing
/// configuration type so the OTel resource builder can consume it.
pub trait InstanceIdentity {
    fn deployment_type(&self) -> DeploymentType;
    fn host_name(&self) -> &str;
    fn home_manager_username(&self) -> Option<&str>;
    fn instance_id(&self) -> String;

    fn deployment_type_attribute(&self) -> KeyValue {
        KeyValue::new("deployment_type", self.deployment_type().as_str())
    }
}

impl InstanceIdentity for Config {
    fn deployment_type(&self) -> DeploymentType {
        DeploymentType::from_config(self)
    }

    fn host_name(&self) -> &str {
        &self.hostname
    }

    fn home_manager_username(&self) -> Option<&str> {
        self.home_manager
            .as_ref()
            .map(|home_manager| home_manager.username.as_str())
    }

    fn instance_id(&self) -> String {
        match self.home_manager_username() {
            Some(username) => format!("{}-home-manager-{}", self.host_name(), username),
            None => format!("{}-nixos", self.host_name()),
        }
    }
}

pub trait DeploymentObservation {
    fn stage(&self) -> Option<DeploymentStage>;
    fn outcome(&self) -> Option<DeploymentOutcome>;
    fn commit(&self) -> Option<&Commit>;
}

impl DeploymentObservation for Deployed {
    fn stage(&self) -> Option<DeploymentStage> {
        Deployed::stage(self)
    }

    fn outcome(&self) -> Option<DeploymentOutcome> {
        Deployed::outcome(self)
    }

    fn commit(&self) -> Option<&Commit> {
        Deployed::commit(self)
    }
}

pub trait DeploymentHistoryObservation {
    fn last_for_stage(&self, stage: DeploymentStage) -> Option<&Deployed>;
    fn last_successful_commit_for_stage(&self, stage: DeploymentStage) -> Option<&Commit>;
}

impl DeploymentHistoryObservation for Deployments {
    fn last_for_stage(&self, stage: DeploymentStage) -> Option<&Deployed> {
        Deployments::last_for_stage(self, stage)
    }

    fn last_successful_commit_for_stage(&self, stage: DeploymentStage) -> Option<&Commit> {
        Deployments::last_successful_commit_for_stage(self, stage)
    }
}

pub trait RemoteStateObservation {
    fn test_commit(&self) -> Option<&Commit>;
    fn prod_commit(&self) -> Option<&Commit>;
    fn distance(&self) -> Option<isize>;
}

impl RemoteStateObservation for LatestCommits {
    fn test_commit(&self) -> Option<&Commit> {
        self.get_test()
    }

    fn prod_commit(&self) -> Option<&Commit> {
        self.get_prod()
    }

    fn distance(&self) -> Option<isize> {
        LatestCommits::distance(self)
    }
}

pub trait FailureObservation {
    fn failure_kind(&self) -> &'static str;
}

impl FailureObservation for NixCommandError {
    fn failure_kind(&self) -> &'static str {
        self.kind()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, tests::make_config};

    fn commit(value: &str) -> Commit {
        Commit::from(value)
    }

    #[test]
    fn deployed_stage_outcome_and_commit_are_mapped() {
        let test_ok = Deployed::TestAligned(commit("aaa"));
        assert_eq!(test_ok.stage(), Some(DeploymentStage::Test));
        assert_eq!(test_ok.outcome(), Some(DeploymentOutcome::Success));
        assert_eq!(test_ok.commit(), Some(&commit("aaa")));

        let prod_failed = Deployed::ProdFailed(commit("bbb"));
        assert_eq!(prod_failed.stage(), Some(DeploymentStage::Prod));
        assert_eq!(prod_failed.outcome(), Some(DeploymentOutcome::Failure));
        assert_eq!(prod_failed.commit(), Some(&commit("bbb")));

        assert_eq!(Deployed::Init.stage(), None);
        assert_eq!(Deployed::Init.outcome(), None);
        assert_eq!(Deployed::Init.commit(), None);
    }

    #[test]
    fn identity_distinguishes_nixos_and_home_manager() {
        let nixos = make_config("/tmp/pullix-test");
        assert_eq!(nixos.deployment_type(), DeploymentType::NixOS);
        assert_eq!(nixos.instance_id(), "foo-nixos");

        let home_manager = Config {
            home_manager: Some(crate::config::HomeManagerConfig {
                username: "alice".into(),
                package: "ignored".into(),
            }),
            ..nixos
        };
        assert_eq!(home_manager.deployment_type(), DeploymentType::HomeManager);
        assert_eq!(home_manager.instance_id(), "foo-home-manager-alice");
    }

    #[test]
    fn remote_state_reports_distance_only_for_distance_variants() {
        let commits = LatestCommits::new(commit("test"), commit("prod"), 3);
        assert_eq!(commits.distance(), Some(3));
        assert_eq!(LatestCommits::Test(commit("test")).distance(), None);
        assert_eq!(LatestCommits::Prod(commit("prod")).distance(), None);
    }

    #[test]
    fn failure_kind_maps_variants() {
        let error = NixCommandError::Execution {
            message: "boom".into(),
        };
        assert_eq!(error.failure_kind(), "execution");
    }
}
