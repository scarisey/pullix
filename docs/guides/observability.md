# Observability and Grafana dashboard

Pullix can export OpenTelemetry metrics and traces over OTLP/HTTP. The repository also contains an importable Grafana dashboard.

## Enable telemetry

Set `otelHttpEndpoint` to the base URL of an OTLP/HTTP collector:

```nix
{
  services.pullix.otelHttpEndpoint = "http://collector:4318";
}
```

When this option is `null` (the default), telemetry is disabled.

Pullix uses OTLP/HTTP with binary protobuf encoding and appends the standard paths to your endpoint:

- `<endpoint>/v1/metrics`
- `<endpoint>/v1/traces`

Provide a base endpoint without a trailing slash or path. Metrics use cumulative temporality and are exported periodically at the polling interval. Traces cover Pullix's poll loop spans.

## Resource identity

Every metric and trace carries these OpenTelemetry resource attributes:

| Attribute | Value |
| --- | --- |
| `service.name` | `pullix` |
| `host.name` | Configured `hostname` |
| `service.instance.id` | `<hostname>-nixos` for NixOS, `<hostname>-home-manager-<username>` for Home Manager |
| `pullix.deployment.type` | `NixOS` or `HomeManager` |

The username in the Home Manager instance ID keeps a Home Manager Pullix and a NixOS Pullix on the same host distinct.

Metric data points additionally carry a `deployment_type` label with the same `NixOS` or `HomeManager` value.

!!! note "Promoting resource attributes"

    Many Prometheus-compatible pipelines store OpenTelemetry resource attributes on a `target_info` metric instead of promoting them to labels on every series. If your pipeline does not expose `host.name`, `service.instance.id`, or `pullix.deployment.type` as labels, configure your collector to promote them (or use `target_info` joins). The bundled dashboard filters by `deployment_type`, `job`, and `instance`.

## Metrics at a glance

Pullix exports metrics for remote state, deployment status and timing, and poll health:

- `pullix_remote_state`, `pullix_commit_distance`
- `pullix_deployment_success`, `pullix_last_deployment_info`, `pullix_deployment_aligned_main`, `pullix_test_prod_aligned`
- `pullix_deployment_duration_seconds`, `pullix_deployment_failures_total`
- `pullix_poll_duration_seconds`, `pullix_polls_total`, `pullix_last_poll_timestamp_seconds`

See the [metrics reference](../reference/metrics.md) for exact labels, values, and semantics.

## Grafana dashboard

The dashboard is stored in the repository at [`dashboards/pullix.json`](https://github.com/scarisey/pullix/blob/main/dashboards/pullix.json). Download the raw file:

- [Download `pullix.json`](https://raw.githubusercontent.com/scarisey/pullix/main/dashboards/pullix.json)

To import it:

1. Configure Pullix with `otelHttpEndpoint` and export metrics to a Prometheus-compatible datasource, such as Prometheus with its OTLP receiver enabled, Grafana Alloy, or an OpenTelemetry Collector pipeline.
2. In Grafana, open **Dashboards → New → Import** and upload `pullix.json`.
3. Select the Prometheus datasource when prompted.
4. Use the `deployment_type`, `job`, and `instance` variables to filter the dashboard.

The dashboard includes a deployment-mode explanation panel plus separate views for NixOS and Home Manager:

- **NixOS:** `test` runs `switch-to-configuration test` (activated, not boot default); `prod` runs `switch-to-configuration switch` (activated and boot default).
- **Home Manager:** both `test` and `prod` run `home-manager switch`. A Home Manager `test` deployment only records which ref was selected; it is not a non-persistent activation or rollback stage. Most Home Manager configurations use only `prodSpec`.

Panels cover current remote commits, last deployments, commit distance, stage success, alignment with `main`, deployment and poll durations, poll rates, failures by kind, and last-poll age.

## Collector setup notes

- Metrics are cumulative. Use a pipeline that preserves cumulative temporality or handles OTLP cumulative sums/histograms correctly.
- Counters and histograms appear in Prometheus form with `_total`, `_bucket`, `_sum`, and `_count` suffixes.
- The dashboard queries `job` and `instance`; make sure those labels exist in your Prometheus datasource, or adjust the dashboard variables to match your collector's labels.
- `pullix_last_deployment_info` and `pullix_remote_state` use label values for commits and outcomes. Old label combinations remain as stale series for the lookback window; prefer the stable numeric metrics for current-state queries, as the dashboard does.
