# NixOS options reference

The NixOS module is exposed as `nixosModules.default`. Enable it by importing it into a `nixosConfiguration` and setting `services.pullix.enable = true`.

The module generates a TOML configuration in the Nix store, passes its path to Pullix through `PULLIX_CONFIG`, creates the state directory with `systemd.tmpfiles`, and installs a `systemd.services.pullix` unit that runs as root.

For the equivalent Home Manager options and their different defaults, see [Home Manager options](home-manager-options.md).

## `services.pullix.enable`

- **Type:** `bool`
- **Default:** `false`
- **Description:** Whether to enable the Pullix deployment service.

## `services.pullix.flakeRepo`

- **Type:** attribute set (submodule)
- **Required**
- **Description:** Repository flake and refs to deploy. Pullix fetches the repository on every poll and resolves `testSpec` and `prodSpec` against it. See [Private repositories](../guides/private-repositories.md) for supported repository types.

### `services.pullix.flakeRepo.type`

- **Type:** one of `"Git"`, `"GitHttp"`, `"GitHttps"`, `"GitSsh"`, `"GitFile"`, `"GitHub"`, `"GitLab"`, `"SourceHut"`, `"Mercurial"`, `"Tarball"`, `"File"`, `"Path"`, `"Indirect"`
- **Required**
- **Description:** Type of flake reference. Pullix's fetch-and-resolve loop only supports Git-backed types: `Git`, `GitHttp`, `GitHttps`, `GitSsh`, `GitFile`, `GitHub`, `GitLab`, and `SourceHut`.

### `services.pullix.flakeRepo.repo`

- **Type:** `str`
- **Required**
- **Description:** Repository identifier or URL. For `GitHub` use `owner/repo`; for `GitLab` use `group/project`; for `SourceHut` use `~user/repo`. For `Git`, `GitHttp`, `GitHttps`, `GitSsh`, and `GitFile`, use the full URL or path appropriate to that type.

### `services.pullix.flakeRepo.host`

- **Type:** `null` or `str`
- **Default:** `null`
- **Description:** Custom host for `GitHub`, `GitLab`, or `SourceHut` (for example a self-hosted GitLab instance). Defaults to `github.com`, `gitlab.com`, or `git.sr.ht` respectively. Ignored by the generic Git types.

### `services.pullix.flakeRepo.prodSpec`

- **Type:** `null` or attribute set (submodule)
- **Default:** `null`
- **Description:** Config for the prod deployment. On NixOS, prod activations use `switch-to-configuration switch`, which activates the configuration and sets it as the boot default. Pullix selects prod when prod is equal to or ahead of test; if `testSpec` is `null`, prod is the only ref.

#### `services.pullix.flakeRepo.prodSpec.ref`

- **Type:** `null` or `str`
- **Default:** `null`
- **Description:** Git reference to track for prod, such as a branch or tag name. Ignored when `rev` is set.

#### `services.pullix.flakeRepo.prodSpec.rev`

- **Type:** `null` or `str`
- **Default:** `null`
- **Description:** Full commit SHA to pin for prod. Takes precedence over `ref`; a pinned commit does not advance as the remote changes.

### `services.pullix.flakeRepo.testSpec`

- **Type:** `null` or attribute set (submodule)
- **Default:** `null`
- **Description:** Config for the test deployment. On NixOS, test activations use `switch-to-configuration test`, which activates the configuration without making it the boot default. Pullix selects test when test is ahead of prod.

#### `services.pullix.flakeRepo.testSpec.ref`

- **Type:** `null` or `str`
- **Default:** `null`
- **Description:** Git reference to track for test, such as a branch or tag name. Ignored when `rev` is set.

#### `services.pullix.flakeRepo.testSpec.rev`

- **Type:** `null` or `str`
- **Default:** `null`
- **Description:** Full commit SHA to pin for test. Takes precedence over `ref`.

## `services.pullix.pollIntervalSecs`

- **Type:** integer
- **Default:** `60`
- **Description:** Polling interval in seconds. Pullix also uses this value as the periodic metric export interval.

## `services.pullix.appDir`

- **Type:** `str`
- **Default:** `"/var/lib/pullix"`
- **Description:** Directory for Pullix state files. Deployment history is stored in `nixos_deployments.json` inside this directory, and `last_report.json` holds details of the latest failed Nix command. The directory is created by `systemd.tmpfiles`.

## `services.pullix.hostname`

- **Type:** `str`
- **Default:** `config.networking.hostName`
- **Description:** Hostname used for the `nixosConfigurations.<hostname>` lookup in the deployed flake.

## `services.pullix.environmentFile`

- **Type:** `null` or path
- **Default:** `null`
- **Description:** Additional environment file for the Pullix systemd service. Use it to pass secrets such as `GITHUB_TOKEN` and `NIX_CONFIG` without storing them in the Nix store.

  For private GitHub HTTPS repositories, set both a token for Pullix's Git fetch and an access token for Nix commands:

  ```dotenv
  GITHUB_TOKEN=ghp_xxx
  NIX_CONFIG=access-tokens = github.com=ghp_xxx
  ```

  `GITHUB_TOKEN` (or `GH_TOKEN`) covers the underlying `git2` fetch; `NIX_CONFIG` covers the `nix` commands. Use a quoted runtime path so Nix does not copy the file into the store, for example `environmentFile = "/run/secrets/pullix.env";` or the path output of a secret manager such as sops-nix.

## `services.pullix.otelHttpEndpoint`

- **Type:** `null` or `str`
- **Default:** `null`
- **Description:** Base URL of an OTLP/HTTP collector, for example `"http://collector:4318"`. Pullix appends `/v1/metrics` and `/v1/traces`. When `null`, telemetry is disabled. See [Observability](../guides/observability.md).

## `services.pullix.privateKey`

- **Type:** `null` or attribute set (submodule)
- **Default:** `null`
- **Description:** SSH private key configuration for accessing Git repositories over SSH. Supplying the key to Pullix's own Git fetch does not automatically configure Nix commands; see [Private repositories](../guides/private-repositories.md).

### `services.pullix.privateKey.path`

- **Type:** path
- **Required**
- **Description:** Path to the SSH private key file, readable by the service. Prefer a quoted runtime path to keep key material out of the Nix store.

### `services.pullix.privateKey.passphrase_path`

- **Type:** path
- **Required**
- **Description:** Path to a file containing the passphrase for the private key, readable by the service.

## `services.pullix.verbose_logs`

- **Type:** `bool`
- **Default:** `false`
- **Description:** When enabled, sets `RUST_LOG=DEBUG` for the service (otherwise `RUST_LOG=INFO`). Application tracing output is only emitted when the tracing subscriber is installed through OTLP configuration; see [Troubleshooting](../guides/troubleshooting.md).

## `services.pullix.keepLast`

- **Type:** integer
- **Default:** `100`
- **Description:** Number of deployment history entries to retain in the state file. Older entries are trimmed before the state is saved.

## `services.pullix.webhooks`

Webhooks are configured per event. Each of the following options is `null` by default and accepts the [webhook submodule](#webhook-submodule-fields).

| Option | Type | Default | Description |
| --- | --- | --- | --- |
| `services.pullix.webhooks.onTestSuccess` | `null` or submodule | `null` | Webhook to call after a successful test deployment. |
| `services.pullix.webhooks.onTestFailure` | `null` or submodule | `null` | Webhook to call after a failed test deployment. |
| `services.pullix.webhooks.onProdSuccess` | `null` or submodule | `null` | Webhook to call after a successful prod deployment. |
| `services.pullix.webhooks.onProdFailure` | `null` or submodule | `null` | Webhook to call after a failed prod deployment. |

### Webhook submodule fields

#### `url`

- **Type:** `str`
- **Required**
- **Description:** Target URL of the webhook endpoint. Supports `<VAR>` environment placeholders.

#### `method`

- **Type:** one of `"GET"`, `"POST"`, `"PUT"`, `"DELETE"`
- **Default:** `"POST"`
- **Description:** HTTP method to use for the webhook request.

#### `headers`

- **Type:** list of `str`
- **Default:** `[]`
- **Description:** Header lines in `"Name: value"` form. Supports `<VAR>` environment placeholders.

#### `data`

- **Type:** `null` or `str`
- **Default:** `null`
- **Description:** Request body, sent only for `POST` requests. Supports `<VAR>` environment placeholders. See [Webhooks](../guides/webhooks.md) for placeholders, delivery behaviour, and secret-handling guidance.

## Related pages

- [Private repositories](../guides/private-repositories.md)
- [Webhooks](../guides/webhooks.md)
- [Observability](../guides/observability.md)
- [Home Manager options](home-manager-options.md)
