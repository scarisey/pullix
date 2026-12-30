# Pullix Grafana Dashboard

`dashboards/pullix.json` is an importable Grafana dashboard for a Pullix deployment.

## Prerequisites

1. Configure Pullix to send OTLP/HTTP telemetry to your collector:

   ```nix
   services.pullix.otelHttpEndpoint = "http://collector:4318";
   ```

   Pullix appends `/v1/metrics` and `/v1/traces` to this endpoint.

2. Export metrics to a Prometheus-compatible datasource (for example Prometheus with its OTLP receiver enabled, or a Grafana Alloy / OpenTelemetry Collector pipeline).

3. Pullix attaches these OTel resource attributes to every metric and trace:

   - `host.name`
   - `service.instance.id`
     - NixOS: `<hostname>-nixos`
     - Home Manager: `<hostname>-home-manager-<username>`
   - `pullix.deployment.type` (`NixOS` or `HomeManager`)

   If your OTLP pipeline does not promote resource attributes to metric labels automatically, configure it to expose them (or join against `target_info`) so the dashboard's `instance` and job variables can distinguish hosts and instances.

## Import

In Grafana, open **Dashboards → New → Import**, upload `dashboards/pullix.json`, and select the Prometheus datasource when prompted.

The dashboard exposes `deployment_type`, `job`, and `instance` variables and includes separate status views for NixOS and Home Manager.

## NixOS vs Home Manager

- **NixOS**
  - `test` runs `switch-to-configuration test` (activated, not boot default).
  - `prod` runs `switch-to-configuration switch` (activated and boot default).
- **Home Manager**
  - Both `test` and `prod` run `home-manager switch`.
  - Home Manager `test` only indicates which configured ref won the deployment decision; it is not a separate non-persistent activation or rollback stage.
  - Most Home Manager configurations use only `prodSpec`.

## Metrics used

- `pullix_remote_state{deployment_type,main_commit,prod_commit,test_commit}` — remote commit info
- `pullix_commit_distance{deployment_type}` — signed test/prod distance (positive means test ahead)
- `pullix_deployment_success{deployment_type,stage}` — 1 success, 0 failure per stage
- `pullix_last_deployment_info{deployment_type,stage,outcome,commit}` — last deployment attempt per stage
- `pullix_deployment_aligned_main{deployment_type,stage}` — last successful stage deployment vs remote `main_commit`: 1 aligned, 0 not aligned, -1 unknown
- `pullix_test_prod_aligned{deployment_type}` — last successful test commit vs last successful prod commit: 1 equal, 0 different, -1 unknown
- `pullix_deployment_duration_seconds_bucket{deployment_type,stage,outcome}`
- `pullix_deployment_failures_total{deployment_type,stage,kind}`
- `pullix_poll_duration_seconds_bucket{deployment_type}`
- `pullix_polls_total{deployment_type,outcome}`
- `pullix_last_poll_timestamp_seconds{deployment_type}`

Counter and histogram metrics assume cumulative temporality, which is what Pullix exports.
