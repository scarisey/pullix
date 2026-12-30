# Home Manager options reference

The Home Manager module is exposed as `homeManagerModules.default`. It runs Pullix as a systemd **user** service (`systemd.user.services.pullix`) and invokes `home-manager switch` instead of `nixos-rebuild`.

The module exposes the same service options as the NixOS module, with the differences below, plus the `services.pullix.homeManager` block. For shared option details and webhook submodule fields, see the [NixOS options reference](nixos-options.md).

## Key differences from NixOS

| Aspect | NixOS | Home Manager |
| --- | --- | --- |
| Service unit | `systemd.services.pullix` (system) | `systemd.user.services.pullix` (user) |
| `appDir` default | `/var/lib/pullix` | `${config.xdg.configHome}/pullix` |
| `hostname` | Defaults to `config.networking.hostName` | Required; no default |
| Target output | `nixosConfigurations.<hostname>` | `homeConfigurations."<username>@<hostname>"` |
| Activation | `switch-to-configuration test` / `switch` | `home-manager switch` for both stages |
| State file | `nixos_deployments.json` | `home_manager_deployments.json` |

For Home Manager, the `test` and `prod` stages both run `home-manager switch`. The stage only records which configured ref was selected; it is not a separate non-persistent activation or rollback stage. Most Home Manager setups configure only `prodSpec`.

`homeManager.username` and `hostname` form the flake attribute Pullix deploys: `<flake>#<username>@<hostname>`.

## Shared options

All shared options have the same types and accepted values as their NixOS counterparts. Their defaults for Home Manager are:

| Option | Type | Home Manager default | Description |
| --- | --- | --- | --- |
| `services.pullix.enable` | `bool` | `false` | Whether to enable the Pullix deployment service. |
| `services.pullix.flakeRepo` | submodule | *required* | Repository flake and refs to deploy. |
| `services.pullix.pollIntervalSecs` | integer | `60` | Polling interval in seconds, also used as the metric export interval. |
| `services.pullix.appDir` | `str` | `${config.xdg.configHome}/pullix` | Directory for the state file; created through `systemd.user.tmpfiles`. |
| `services.pullix.hostname` | `str` | *required* | Hostname used with the username in the `homeConfigurations."<username>@<hostname>"` lookup. |
| `services.pullix.environmentFile` | `null` or path | `null` | Environment file for secrets and tokens. |
| `services.pullix.otelHttpEndpoint` | `null` or `str` | `null` | Base URL of an OTLP/HTTP collector; telemetry is disabled when `null`. |
| `services.pullix.privateKey` | `null` or submodule | `null` | SSH key and passphrase paths for Pullix's Git fetch. |
| `services.pullix.verbose_logs` | `bool` | `false` | Sets `RUST_LOG=DEBUG` when enabled. |
| `services.pullix.keepLast` | integer | `100` | Number of deployment history entries to retain. |
| `services.pullix.webhooks` | submodule | all events `null` | Per-event webhooks: `onTestSuccess`, `onTestFailure`, `onProdSuccess`, `onProdFailure`. |

The `flakeRepo` fields (`type`, `repo`, `host`, `prodSpec`, `testSpec`), `privateKey` fields (`path`, `passphrase_path`), and webhook fields (`url`, `method`, `headers`, `data`) are identical to the [NixOS options](nixos-options.md#servicespullixflakerepo).

## `services.pullix.homeManager`

- **Type:** attribute set (submodule)
- **Default:** `{}`
- **Description:** Home Manager-specific configuration for the service wrapper and state directory.

### `services.pullix.homeManager.package`

- **Type:** package
- **Default:** `config.programs.home-manager.package`
- **Description:** The `home-manager` package to invoke. Pullix wraps it with the required tools (`coreutils`, `gnutar`, `xz`, `gzip`, `gitMinimal`, `systemd`, and the configured OpenSSH package) on `PATH`.

### `services.pullix.homeManager.nixBinPath`

- **Type:** list of path
- **Default:** `["/nix/var/nix/profiles/default/bin" "/run/current-system/sw/bin"]`
- **Description:** Directories appended to `PATH` for the wrapped `home-manager`, so the correct `nix` binary is found even in a standalone Home Manager setup.

### `services.pullix.homeManager.username`

- **Type:** `str`
- **Default:** `config.home.username`
- **Description:** Username used in the `home-manager switch --flake <flake>#<username>@<hostname>` invocation and as the owner of the state directory.

### `services.pullix.homeManager.group`

- **Type:** `str`
- **Default:** `config.home.username`
- **Description:** Group used for the state directory.

## Home Manager example

```nix
{ config, ... }:
{
  services.pullix = {
    enable = true;
    hostname = "foo";
    pollIntervalSecs = 60;

    flakeRepo = {
      type = "GitHub";
      repo = "your-user/home-config";
      prodSpec.ref = "main";
    };

    homeManager = {
      username = config.home.username;
    };
  };
}
```

With the defaults above, this deploys `homeConfigurations."<config.home.username>@foo"` from the configured repository. See the [Home Manager quick start](../getting-started/home-manager.md) for the flake setup and lingering requirement.

## Related pages

- [Home Manager quick start](../getting-started/home-manager.md)
- [How it works](../how-it-works.md)
- [NixOS options reference](nixos-options.md)
