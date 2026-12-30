# Metrics reference

Pullix exports OpenTelemetry metrics over OTLP/HTTP when `otelHttpEndpoint` is configured. Counters and histograms use cumulative temporality. Export happens periodically at `pollIntervalSecs`.

Every data point carries the `deployment_type` label (`NixOS` or `HomeManager`), and every metric and trace carries the resource attributes described in [Observability](../guides/observability.md).

## Metric summary

| Metric | Type | Labels | Meaning |
| --- | --- | --- | --- |
| `pullix_remote_state` | Gauge | `deployment_type`, `main_commit`, `prod_commit`, `test_commit` | Always `1`; identifies the resolved remote commits. |
| `pullix_commit_distance` | Gauge | `deployment_type` | Signed commit distance between test and prod. |
| `pullix_deployment_success` | Gauge | `deployment_type`, `stage` | `1` if the last attempt for the stage succeeded, `0` if it failed. |
| `pullix_last_deployment_info` | Gauge | `deployment_type`, `stage`, `outcome`, `commit` | Always `1`; identifies the last attempt for each stage. |
| `pullix_deployment_aligned_main` | Gauge | `deployment_type`, `stage` | Whether the last successful stage deployment equals the remote `main` commit. |
| `pullix_test_prod_aligned` | Gauge | `deployment_type` | Whether the last successful test and prod deployments are on the same commit. |
| `pullix_deployment_duration_seconds` | Histogram | `deployment_type`, `stage`, `outcome` | Duration of deployment attempts, in seconds. |
| `pullix_deployment_failures_total` | Counter | `deployment_type`, `stage`, `kind` | Failed deployment attempts by failure kind. |
| `pullix_poll_duration_seconds` | Histogram | `deployment_type` | Duration of poll loop iterations, in seconds. |
| `pullix_polls_total` | Counter | `deployment_type`, `outcome` | Poll loop iterations by outcome. |
| `pullix_last_poll_timestamp_seconds` | Gauge | `deployment_type` | Unix timestamp of the last completed poll. |

## Label values

| Label | Values |
| --- | --- |
| `deployment_type` | `NixOS`, `HomeManager` |
| `stage` | `test`, `prod` |
| `outcome` (deployments) | `success`, `failure` |
| `outcome` (polls) | `success`, `failure` |
| `kind` | `build`, `switch`, `home_manager`, `execution` |
| `main_commit`, `prod_commit`, `test_commit` | Full commit SHA, or `unknown` when a ref could not be resolved. |

## Metric semantics

### Remote state

`pullix_remote_state` is an info-style gauge recorded when the fetched repository has a `main` branch (falling back to `master`). `prod_commit` or `test_commit` is `unknown` when that spec does not resolve. Because the commits are label values, every new commit creates a new time series; use the `main_commit` label for tables and queries, not for long-range history.

`pullix_commit_distance` is emitted when both refs resolve and are comparable:

- positive: test is ahead of prod by that many commits;
- negative: prod is ahead of test;
- `0`: the refs point at the same commit.

It is not emitted when only one ref resolves, and a poll fails without a deployment when the two refs have diverged.

### Deployment state

`pullix_deployment_success` is reported for each stage that has at least one history entry. It records the outcome of the most recent attempt for that stage, whether that attempt was a test or a prod deployment.

`pullix_last_deployment_info` is an info metric for display: labels carry the stage, outcome, and commit of the latest attempt for each stage, and the value is always `1`. A new outcome or commit produces a new series. Use `pullix_deployment_success` for stable current-state queries; use the info metric for tables that need the commit of the last attempt.

`pullix_deployment_aligned_main` compares the last **successful** deployment of each stage with the fetched `main` commit:

| Value | Meaning |
| --- | --- |
| `1` | Aligned: last successful stage commit equals `main_commit`. |
| `0` | Not aligned: both exist but differ. |
| `-1` | Unknown: `main_commit` or a successful stage commit is missing. |

`pullix_test_prod_aligned` compares the last successful test commit with the last successful prod commit:

| Value | Meaning |
| --- | --- |
| `1` | Equal. |
| `0` | Different. |
| `-1` | Unknown: either stage has no successful deployment yet. |

Alignment gauges are recorded for both stages on every completed poll iteration.

### Deployment timing and failures

`pullix_deployment_duration_seconds` observes each deployment attempt around the selected Nix/Home Manager execution, labelled with stage and outcome.

`pullix_deployment_failures_total` increments on a failed attempt with `kind` identifying the failure stage:

- `build`: `nix build` failed;
- `switch`: `switch-to-configuration` failed;
- `home_manager`: the `home-manager` command failed;
- `execution`: a command could not be spawned or its output could not be interpreted.

### Poll health

`pullix_polls_total` increments once per completed poll iteration. A deployment failure is still a completed poll: it is counted under `pullix_deployment_failures_total`, while the poll outcome remains `success`. A poll outcome of `failure` means the loop iteration itself failed (for example, state loading, Git fetch, ref resolution, or diverged refs), after which the process exits and systemd restarts it.

`pullix_poll_duration_seconds` observes the full iteration duration, including fetch, decision, deployment, and state persistence. `pullix_last_poll_timestamp_seconds` records the Unix timestamp when the iteration completed.

## Related pages

- [Observability guide](../guides/observability.md)
- [Grafana dashboard file](https://github.com/scarisey/pullix/blob/main/dashboards/pullix.json)
- [How it works](../how-it-works.md)
