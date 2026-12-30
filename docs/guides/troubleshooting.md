# Troubleshooting

## Inspect the service

For NixOS:

```bash
systemctl status pullix
```

For Home Manager:

```bash
systemctl --user status pullix
```

Application-level tracing is set up together with the OTLP exporter. If `otelHttpEndpoint` is not configured, `verbose_logs = true` still sets `RUST_LOG=DEBUG` for the service, but Pullix does not install a tracing subscriber and application log lines are not emitted. With telemetry enabled, logs are written to stderr as well as exported, and `journalctl` shows them. Without telemetry, use the state files and `last_report.json` described below.

## Inspect state and failure reports

The state directory is controlled by `appDir`:

| Mode | Default `appDir` | State file |
| --- | --- | --- |
| NixOS | `/var/lib/pullix` | `nixos_deployments.json` |
| Home Manager | `${config.xdg.configHome}/pullix` | `home_manager_deployments.json` |

The state file is a JSON array of deployment records. It records both successful and failed attempts, including the commit SHA. Each entry looks like one of:

```json
[
  "Init",
  { "TestAligned": "0123456789abcdef0123456789abcdef01234567" },
  { "ProdAligned": "89abcdef0123456789abcdef0123456789abcdef" },
  { "TestFailed": "fedcba9876543210fedcba9876543210fedcba98" }
]
```

When a Nix or Home Manager command fails, Pullix writes the error, command output, and hostname to `last_report.json` in `appDir`. The file is replaced on the next failure.

## Common problems

### Nothing is being deployed

Check the following:

- The configured ref actually exists in the fetched remote. `ref` can be a branch or tag; `rev` must be a full commit SHA.
- The selected commit is not already present in that stage's history. A successful or failed commit is only processed once per stage.
- The deployed flake contains the expected output: `nixosConfigurations.<hostname>` for NixOS, or `homeConfigurations."<username>@<hostname>"` for Home Manager.
- The `hostname` and, for Home Manager, `homeManager.username` values match the target output name.
- Both refs still share ancestry. If a test branch was rebased away from prod, the commits diverge and every poll fails until the refs are aligned or the configuration is changed.

### A failed deployment is not retried

Failed commits are intentionally remembered so a broken commit is not rebuilt every poll. Fix the problem and push a new commit to the selected ref. If you really need to retry the same commit, stop the service, remove the relevant history entry (or delete the state file), and start the service again. Deleting state forgets every previous deployment, so the next poll can redeploy the currently selected commit.

The `keepLast` option limits how many entries are retained. Once an old entry is trimmed, that commit is no longer remembered.

### Authentication or flake fetch fails

Both Pullix's Git fetch and the Nix/Home Manager command need credentials for a private repository.

- For GitHub HTTPS, set `GITHUB_TOKEN` or `GH_TOKEN` for Pullix's Git fetch and `NIX_CONFIG` with `access-tokens` for Nix.
- Confirm the token has read access to the repository.
- For SSH, verify the key and passphrase files are readable by the service user and that Nix/Home Manager can also access the repository. See [Private repositories](private-repositories.md).

### A Home Manager service stops after logout

Systemd user services stop when the user's last session ends unless lingering is enabled. Run `loginctl enable-linger <username>` or set `users.users.<username>.linger = true` in your NixOS configuration.

### The service restarts in a loop

Check `systemctl status` (or `systemctl --user status`) for the exit code. Common causes are a missing environment file, a missing variable referenced by a webhook `<VAR>` placeholder, or credentials that prevent startup. Since webhook placeholders are expanded at startup, a missing variable prevents the service from starting at all. Fix the environment file or configuration and restart the unit.

### Telemetry is missing from Grafana

- Confirm `otelHttpEndpoint` is a base URL such as `http://collector:4318`; Pullix appends `/v1/metrics` and `/v1/traces`.
- Make sure the collector accepts OTLP/HTTP protobuf (not just gRPC) and exports to your Prometheus-compatible datasource.
- Metrics are exported at the polling interval. Counters and histograms assume cumulative temporality.
- The dashboard expects `deployment_type`, `job`, and `instance` labels. If resource attributes are not promoted to labels by your pipeline, configure the collector or adjust the dashboard variables.

### Webhooks are not arriving

- Check that the endpoint returns a 2xx response. Non-2xx responses and network errors are logged but otherwise ignored, and Pullix does not retry.
- Confirm every `<VAR>` placeholder in the URL, headers, and data is set in the service environment.
- `data` is only sent for `POST` requests. For `GET`, `PUT`, or `DELETE`, the body is ignored.
- Header entries must use the `"Name: value"` format.
- Webhooks only fire when a deployment was actually attempted. A poll that does nothing sends no request.

### Pullix did not restart after updating itself

Pullix checks `NeedDaemonReload` for the `pullix` unit after a **successful** deployment, records telemetry and calls webhooks, then re-execs itself. If a deployment failed, the check is skipped. You can manually restart the unit after fixing the failure:

```bash
sudo systemctl restart pullix      # NixOS
systemctl --user restart pullix    # Home Manager
```
