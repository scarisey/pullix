use anyhow::{Context, Result};
use pullix::{
    config::Config,
    git::Git,
    observability::setup,
    systemd::{SystemdServiceHandler, SystemdUserServiceHandler},
    telemetry::{NoopTelemetry, Telemetry},
    webhooks::WebhooksImpl,
    *,
};
use tracing::debug;

#[tokio::main]
async fn main() -> Result<()> {
    let config_path = std::env::var("PULLIX_CONFIG").context("Can't find PULLIX_CONFIG env var")?;
    let config = Config::load_from_path(&config_path)
        .with_context(|| format!("Failed to load config from {}", config_path))?;

    let observability = setup(&config)
        .inspect_err(|err| {
            eprintln!("Failed to setup OTEL: {}", err);
        })
        .ok()
        .flatten();

    debug!("Pullix starting...");

    let git = Git::new()?;

    let result = {
        let noop = NoopTelemetry;
        let telemetry: &dyn Telemetry = match &observability {
            Some(observability) => observability.telemetry(),
            None => &noop,
        };

        match &config.home_manager {
            Some(hm_config) => {
                let nix_cmd = nix_commands::HomeManagerSwitch::new(hm_config);
                let service_handler = SystemdUserServiceHandler;
                let webhooks = WebhooksImpl::new(&config.webhooks)?;
                run_pullix(
                    &config,
                    &git,
                    &nix_cmd,
                    &nix_cmd,
                    &service_handler,
                    telemetry,
                    &webhooks,
                )
                .await
            }
            None => {
                let service_handler = SystemdServiceHandler;
                let webhooks = WebhooksImpl::new(&config.webhooks)?;
                run_pullix(
                    &config,
                    &git,
                    &nix_commands::Test,
                    &nix_commands::Prod,
                    &service_handler,
                    telemetry,
                    &webhooks,
                )
                .await
            }
        }
    };

    drop(observability);

    debug!("Pullix run completed successfully.");
    result
}
