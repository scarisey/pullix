# Feature: Improve Pullix Observability

## Summary

Make a Pullix deployment observable through an importable Grafana dashboard, backed by cleaner and more useful OpenTelemetry metrics.

The implementation must:

- provide an importable Grafana dashboard that works for both deployment modes;
- distinguish Pullix on NixOS from Pullix on Home Manager, including their different test/production semantics;
- expose stable, low-cardinality metrics that are easy to query in PromQL;
- keep observability behind a hexagonal output port, with OTel-specific code in an adapter;
- preserve single-responsibility boundaries between domain state, application orchestration, telemetry setup, metric definitions, and export mapping.

## Current State

Pullix sends OTLP/HTTP metrics and traces when `services.pullix.otelHttpEndpoint` is configured. It currently exposes two gauges:

| Metric | Labels | Value |
|---|---|---|
| `pullix_remote_state` | `deployment_type`, `main_commit`, `prod_commit`, `test_commit` | always `1` |
| `pullix_last_deployment` | `deployment_type`, `deployed`, `commit` | always `1` |

`deployment_type` is `"NixOS"` or `"HomeManager"`.

### Current Limitations

- `pullix_last_deployment` encodes state transitions in changing label values (`deployed`, `commit`). Each deployment creates a new time series, and old series linger in Prometheus for the lookback window.
- `TestFailed` and `ProdFailed` both become `deployed="fail"`, so the failing stage cannot be determined from metrics.
- `Deployed::Init` produces no last-deployment metric until the first deployment completes.
- The OTel resource has `service.name="pullix"` only. It has no host or instance identity, so multiple hosts are indistinguishable unless externally labelled.
- Metrics are always `1`; commit distance, deployment duration, failure kind, poll health, and last-deployment time cannot be queried numerically.
- NixOS and Home Manager have different semantics:
  - NixOS `test` runs `switch-to-configuration test` (activated, not boot default); `prod` runs `switch-to-configuration switch` (boot default).
  - Home Manager uses `home-manager switch` for both `test` and `prod`. For Home Manager, `test` only indicates which ref was selected; it is not a separate non-persistent activation stage. Most Home Manager setups configure only `prodSpec`.
- `main.rs` returns early on `run_pullix` errors and skips provider shutdown.
- `SystemdServiceHandler::restart_self` execs a new process from inside deployment execution, potentially before the latest metric is recorded or exported and before webhooks run.

## Goals

1. Add an importable Grafana dashboard under `dashboards/pullix.json`.
2. Add stable numeric deployment, remote-state, and poll-health metrics.
3. Add OTel resource identity so NixOS and Home Manager instances on the same or different hosts can be distinguished.
4. Expose failure stage and failure kind separately.
5. Introduce a telemetry output port and keep OTel code entirely in the observability adapter.
6. Split observability setup, metric families, and mapping adapters cleanly.
7. Fix telemetry loss on shutdown and self-restart.

## Non-Goals

- Full hex architecture refactor of all existing infrastructure (for example introducing ports for `Git` and deployment state persistence). Those are noted as existing debt and may be separate work.
- Replacing the deployment state file format solely for metrics, unless last-deployment timestamps are implemented.
- Alert rule provisioning. Dashboard import only; alerts can be a follow-up.
- Reworking deployment decision logic.

## Metric Design

### Metric Semantics

- Preserve existing `deployment_type` label values: `"NixOS"` and `"HomeManager"`.
- Use `stage` values `"test"` and `"prod"`.
- Use `outcome` values `"success"` and `"failure"`.
- Preserve `pullix_remote_state` as an info-style metric for remote commit tables.
- Prefer stable numeric gauges for current status, so the same series transitions between values instead of creating new label sets.

### Proposed Metrics

| Metric | Type | Labels | Purpose |
|---|---|---|---|
| `pullix_remote_state` | Gauge | `deployment_type`, `main_commit`, `prod_commit`, `test_commit` | Remote commit info table |
| `pullix_commit_distance` | Gauge | `deployment_type` | Signed test/prod distance from `LatestCommits::Distance`; positive means test ahead, negative means prod ahead |
| `pullix_deployment_success` | Gauge | `deployment_type`, `stage` | `1` if last deployment for that stage succeeded, `0` if failed; absent if never deployed |
| `pullix_last_deployment_info` | Gauge | `deployment_type`, `stage`, `outcome`, `commit` | Info metric for display of latest deployment and commit |
| `pullix_deployment_duration_seconds` | Histogram | `deployment_type`, `stage`, `outcome` | Deployment attempt duration |
| `pullix_deployment_failures_total` | Counter | `deployment_type`, `stage`, `kind` | Failed deployment attempts by error kind |
| `pullix_poll_duration_seconds` | Histogram | `deployment_type` | Poll loop iteration duration |
| `pullix_polls_total` | Counter | `deployment_type`, `outcome` | Poll loop success/failure count |
| `pullix_last_poll_timestamp_seconds` | Gauge | `deployment_type` | Unix timestamp of last completed poll |

Optional follow-ups:

- `pullix_last_deployment_timestamp_seconds{deployment_type, stage}`: requires persisting deployment timestamps in state or accepting process-lifetime accuracy.
- `pullix_config_info{deployment_type, repo, host, test_ref, prod_ref}` = `1`: useful configuration table; must exclude secrets, keys, tokens, and webhook URLs.

If counters or histograms are added, change the metric exporter to cumulative temporality instead of the current delta temporality; cumulative is the safer default for Prometheus-compatible backends.

The existing `pullix_last_deployment` may be retained temporarily for compatibility, but the dashboard must use the new metrics. It should eventually be removed or documented as deprecated.

## Resource Identity

Add OTel resource attributes in the observability adapter:

- `host.name`: configured hostname
- `service.instance.id`: unique per Pullix deployment instance
  - NixOS: `<hostname>-nixos`
  - Home Manager: `<hostname>-home-manager-<username>`
- `pullix.deployment.type`: `"NixOS"` or `"HomeManager"`

Including the username for Home Manager avoids collisions when a NixOS system Pullix and a Home Manager user Pullix run on the same host.

Prometheus/OTLP backend documentation must explain how to promote these resource attributes to labels if the backend does not expose them as metric labels by default.

## Grafana Dashboard

Add `dashboards/pullix.json` as an importable Grafana dashboard.

### Dashboard Inputs and Variables

- Import input for the Prometheus datasource, e.g. `${DS_PROMETHEUS}`.
- `deployment_type` variable: `All`, `NixOS`, `HomeManager`.
- `instance` / `job` variable for selecting hosts/instances.
- All panels should include mode and instance in legends or titles where relevant.

### Panels

- **Mode explanation** text panel describing NixOS test/prod semantics versus Home Manager both running `home-manager switch`.
- **Fleet overview** tables:
  - current remote state (`main`, `prod`, `test` commits);
  - current last deployment (`stage`, `outcome`, `commit`);
  - latest poll timestamp and poll failures.
- **NixOS deployments** section:
  - prod/test success status;
  - deployment timeline/status history;
  - drift or alignment between deployed and remote prod commit.
- **Home Manager deployments** section:
  - prod/test status labeled clearly as Home Manager switch targets, noting that `test` is not a separate rollback stage;
  - same commit/status tables.
- **Deployment history** table/timeline based on `pullix_last_deployment_info` and numeric status metrics.
- **Poll health / deployment durations** panels from the new poll and deployment metrics.

Where label churn prevents reliable timeline queries, the dashboard must use the stable numeric metrics rather than the info metric.

## Architecture

### Hexagonal Boundaries

- Domain/application code depends on a telemetry output port, not concrete OTel metric structs.
- The OTel implementation lives in the observability adapter and implements that port.
- The adapter may depend inward on domain types and implement adapter-local mapping traits for existing structs.
- `main.rs` is the composition root that constructs configuration, telemetry, nix, systemd, webhook, and git implementations and injects them.
- Telemetry provider setup and shutdown belong to the observability adapter, not core loop logic.

Proposed port shape (may be split into narrower ports if needed):

```rust
pub trait Telemetry {
    fn remote_state(
        &self,
        identity: &Config,
        main_commit: &Commit,
        commits: &LatestCommits,
    );
    fn deployment(&self, identity: &Config, deployed: &Deployed);
    fn deployment_status(&self, identity: &Config, history: &Deployments);
    fn poll(&self, identity: &Config, outcome: PollOutcome, duration: Duration);
    fn flush(&self);
}
```

`run_pullix` should accept `&impl Telemetry` (or injected narrow ports) and should have no imports of concrete OTel metric types. Tests use a no-op or recording implementation.

### Extension Traits on Existing Types

Prefer traits to add observability information to existing structs rather than creating parallel DTOs or adding telemetry fields to domain types. Observability-specific traits are defined and implemented in the observability adapter, not in domain modules.

Mapping information needed:

- `Config` / identity: deployment type, host name, Home Manager username if present, instance ID.
- `Deployed`: stage, outcome, commit.
- `Deployments`: last deployment per stage.
- `ShouldDeploy` / deployment action: selected stage for timing and error metrics.
- `LatestCommits`: test/prod commits and signed distance.
- `NixCommandError`: failure kind: `build`, `switch`, `home_manager`, or `execution`.

Domain types may expose neutral intrinsic accessors when useful (for example `Deployed::stage()`, `Deployments::last_for_stage()`, `LatestCommits::distance()`), but domain modules must not import OTel types, metric names, or exporter configuration. Implementations that require access to private fields stay near those fields and delegate to neutral accessors.

### Single Responsibility

Split observability by responsibility:

- `observability/setup.rs`: OTel resource, tracer/meter providers, exporters, subscriber setup, and a `TelemetryGuard` owning shutdown.
- `observability/adapters.rs`: adapter-local traits and impls for mapping existing domain types to metric labels/attributes.
- `observability/metrics/remote_state.rs`: remote state and commit distance instruments.
- `observability/metrics/deployment.rs`: deployment status, info, duration, and failure instruments.
- `observability/metrics/poll.rs`: poll health and duration instruments.

Avoid a single monolithic `PullixMetrics` god object. An `OtelTelemetry` adapter may implement the telemetry port and delegate to the focused metric recorders.

`run_pullix` remains responsible for orchestration. Deployment timing and outcome recording should be handled in the application orchestration around the `NixCommands` call, not inside domain state types or metric setup code.

### Existing Architectural Debt

The following are pre-existing hexagonal gaps and are optional follow-ups unless needed by the metrics work:

- `Deployments::load_from_path` / `save_to_path` perform file I/O inside the deployment module; a `DeploymentStateStore` port would be stricter.
- `Git` is a concrete infrastructure type passed to the loop; a `RemoteGit` port would isolate `git2`.
- `ShouldDeploy::run` mixes decision and execution/orchestration; a dedicated application service would separate them.

## Lifecycle Fixes

1. Ensure meter and tracer providers are shut down even when `run_pullix` returns an error (for example with a `TelemetryGuard` using `Drop`, or by capturing the result before shutdown).
2. When self-restart is required, record the latest deployment metrics and run webhooks before exec, and flush telemetry before replacing the process. At minimum, force-flush the telemetry port/providers before `restart_self`.
3. If no `otel_http_endpoint` is configured, treat telemetry as intentionally disabled rather than logging a setup failure.

## Implementation Plan

1. Add resource identity and `TelemetryGuard` in `observability/setup.rs`.
2. Introduce the telemetry output port and a no-op/test implementation.
3. Add adapter-local mapping traits and implementations for `Config`, `Deployed`, `Deployments`, `LatestCommits`, and `NixCommandError`.
4. Add stable metrics: deployment success, last-deployment info, commit distance, poll health, deployment timing/failure kind if error plumbing is available.
5. Record deployment attempts and timing in application orchestration; keep domain types free of OTel.
6. Fix shutdown and self-restart export ordering.
7. Add `dashboards/pullix.json` using the new metrics and mode-specific labels/notes.
8. Document OTLP endpoint, collector/Prometheus resource attribute promotion, dashboard import, and NixOS versus Home Manager semantics in README or `dashboards/README.md`.
9. Update tests for changed signatures and add tests for trait mappings.

## Testing and Verification

- `cargo test` passes.
- Unit tests cover `Deployed` stage/outcome/commit mapping, `Deployments` last-per-stage lookup, `LatestCommits::distance`, and `NixCommandError` failure kinds.
- Metric tests using an in-memory exporter or recording fake verify labels and values for success/failure and NixOS/HomeManager.
- Telemetry port tests verify no-op behavior and shutdown/flush paths.
- Dashboard JSON is valid JSON and imports into Grafana with a Prometheus datasource input.
- Panel queries are checked against Prometheus metric names and label choices; no panel depends on ambiguous `deployed="fail"` or stale label-transition queries.

## Acceptance Criteria

- A user can import `dashboards/pullix.json` into Grafana and select a Prometheus datasource.
- The dashboard clearly separates NixOS and Home Manager views or rows, and does not describe Home Manager `test` as a NixOS-style test activation.
- Multiple Pullix instances on different hosts, and NixOS plus Home Manager Pullix on the same host, can be distinguished via resource identity.
- Current deployment status is queryable through stable numeric series.
- Test and prod failures are distinguishable.
- Remote commits, last commits, commit distance, poll health, and deployment duration are visible.
- The core loop depends on a telemetry port, not concrete OTel metric types.
- OTel setup, mapping, and metric families are separated cleanly and domain modules contain no OTel-specific code.
- Telemetry is shut down or flushed correctly on normal exit, error exit, and self-restart.
