# How it works

Pullix is a long-running process that repeatedly polls a remote Git repository. Each poll is independent: Pullix loads its local state, fetches refs, decides whether a deployment is needed, and records the result.

## The poll loop

1. **Load state.** Pullix reads its deployment history file from `appDir`. On first start, or if the file cannot be read, it begins with an initial empty history.
2. **Fetch refs.** It creates a temporary local Git repository and fetches all refs from the configured remote. Local tags are deleted before each fetch so moved or deleted remote tags are picked up.
3. **Resolve refs.** The `testSpec` and `prodSpec` are resolved against the fetched refs.
4. **Compare commits.** When both refs resolve, Pullix calculates their commit distance. When only one resolves, that ref is considered on its own.
5. **Choose a deployment.** Pullix compares the selected commit with its deployment history and either deploys it or does nothing.
6. **Activate.** The selected commit is built and activated using the NixOS or Home Manager strategy.
7. **Persist and report.** The outcome is saved to state, telemetry is recorded, and matching webhooks are called.

## Resolving refs

Each spec (`testSpec` and `prodSpec`) can contain `ref`, `rev`, or both.

| Field | Type | How Pullix resolves it |
| --- | --- | --- |
| `ref` | Branch or tag name | Tries the direct reference, then `refs/heads/<ref>`, then `refs/tags/<ref>`. |
| `rev` | Full commit SHA | Parsed directly as a commit ID. |
| both | — | `rev` takes precedence over `ref`. |
| neither | — | The spec resolves to nothing. |

If both specs resolve to nothing, the poll fails with `Could not find commits`. If exactly one spec resolves, Pullix only considers that ref. A pinned `rev` does not move, so once that commit has been processed, Pullix has nothing new to deploy until you change the configuration.

Use `ref` for branches or tags that should advance. Use `rev` only when you intentionally want to pin an exact commit.

## Deployment decision

When both refs resolve to commits on the same line of history, the signed distance determines which ref is selected:

- **Positive distance:** test is ahead of prod.
- **Zero or negative distance:** prod is equal to or ahead of test.

Pullix then applies these rules:

| Situation | Result |
| --- | --- |
| Test ahead, test commit not in history | Deploy **test** |
| Prod ahead or equal, prod commit not in history | Deploy **prod** |
| Selected commit already in that stage's history | Do nothing |
| Only test resolves, test commit not in history | Deploy **test** |
| Only prod resolves, prod commit not in history | Deploy **prod** |
| Both resolve, but neither is an ancestor of the other | Poll fails: the refs have diverged |

History is tracked separately for test and prod. A commit that succeeded or failed for a stage is considered seen for that stage: **failed commits are not retried** until the ref advances to a different commit. The state file can be edited or removed manually to force a retry, with the caveat that deleting it forgets all previous deployments.

The distance calculation requires the two commits to share ancestry. Branches that diverged (for example, a rebased test branch) are not comparable, and the poll fails until they are aligned again.

## Activation

| Mode | Stage | What Pullix runs |
| --- | --- | --- |
| NixOS | test | `nix build <flake>#nixosConfigurations.<hostname>.config.system.build.toplevel`, then `<toplevel>/bin/switch-to-configuration test` |
| NixOS | prod | The same build, then `<toplevel>/bin/switch-to-configuration switch` |
| Home Manager | test or prod | `home-manager switch --flake <flake>#<username>@<hostname>` |

For NixOS, `test` activates the configuration without making it the boot default, while `switch` activates it and sets it as the boot default. For Home Manager, both stages produce a normal Home Manager generation; the stage only records which configured ref won the decision.

The deployed commit SHA is passed to the flake URL as `rev=<commit>`, so the activated configuration is always the exact commit Pullix resolved during the poll.

## State and failure handling

State is stored in `appDir`:

| File | Purpose |
| --- | --- |
| `nixos_deployments.json` | NixOS deployment history |
| `home_manager_deployments.json` | Home Manager deployment history |
| `last_report.json` | Details of the most recent failed Nix/Home Manager command |

`keepLast` limits how many history entries are retained; older entries are trimmed before the file is written. Once an entry is trimmed, that commit is no longer remembered for deduplication and can be deployed again if its ref selects it later.

There are two kinds of failures:

- **Deployment failure:** the build or switch command exits unsuccessfully. Pullix marks the commit as failed for that stage, writes `last_report.json`, calls failure telemetry and webhooks, and keeps polling on the next interval.
- **Poll failure:** loading state, fetching refs, or resolving/comparing commits fails (for example, diverged refs). Pullix records the poll failure and exits; systemd restarts the service after its restart delay.

## Self-updates

After a successful deployment, Pullix asks systemd whether the `pullix` unit needs a daemon reload (`systemctl [--user] show pullix --property=NeedDaemonReload`). This detects deployments that changed Pullix's own package or service definition.

If a reload is needed, Pullix first records the deployment metrics and calls webhooks, flushes telemetry, and then replaces itself with a fresh copy of the executable using the same arguments and environment. Deployment failures do not trigger this check.

## Next steps

- [Private repositories](guides/private-repositories.md) — credentials for fetching and building private flakes
- [Webhooks](guides/webhooks.md) — notifications and request templating
- [Observability](guides/observability.md) — metrics, traces, and the Grafana dashboard
- [Metrics reference](reference/metrics.md) — every exported metric and label
