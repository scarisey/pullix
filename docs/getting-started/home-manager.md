# Home Manager quick start

The Home Manager module runs Pullix as a systemd **user** service. Instead of invoking `nixos-rebuild`, it runs:

```text
home-manager switch --flake <flake>#<username>@<hostname>
```

Use this mode when you want Pullix to deploy a Home Manager configuration.

## Prerequisites

- A flake that exposes a `homeConfigurations."<username>@<hostname>"` output.
- A Git repository containing that flake that the user can fetch.
- Home Manager configured as a flake.

## 1. Add the flake input and module

Add Pullix and Home Manager to your flake inputs, then import the Home Manager module in your home configuration:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    home-manager = {
      url = "github:nix-community/home-manager";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    pullix.url = "github:scarisey/pullix";
  };

  outputs = { self, nixpkgs, home-manager, pullix, ... }: {
    homeConfigurations."alice@foo" = home-manager.lib.homeManagerConfiguration {
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
      modules = [
        ./home.nix
        pullix.homeManagerModules.default
      ];
    };
  };
}
```

The output name is `"<username>@<hostname>"`. Pullix uses it when invoking `home-manager switch`, so keep the username and hostname in the output name and in the Pullix options in sync.

## 2. Configure the service

In `home.nix`:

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

    homeManager.username = config.home.username;
  };
}
```

With this configuration Pullix runs:

```text
home-manager switch --flake github:your-user/home-config?rev=<commit>#alice@foo
```

The module creates a wrapped `home-manager` executable with the tools it needs (`git`, `tar`, `gzip`, `xz`, `ssh`, `nix`, and the NixOS system profile paths) on `PATH`.

!!! info "Home Manager test and prod"

    Both stages run `home-manager switch`. A Home Manager `test` deployment only means Pullix selected the test ref; it is not a separate non-persistent activation or rollback stage. Most Home Manager setups configure only `prodSpec`.

## 3. Switch and verify

Apply your Home Manager configuration:

```bash
home-manager switch --flake .#alice@foo
```

Check the user service:

```bash
systemctl --user status pullix
```

The state directory defaults to `${config.xdg.configHome}/pullix`, and deployment history is stored in `home_manager_deployments.json` inside it.

!!! warning "Run without an active login session"

    A systemd user service normally starts with the user's systemd manager. Enable lingering so the user manager starts at boot and stays running while the user is logged out:

    ```nix
    users.users.alice.linger = true;
    ```

    Alternatively, run `loginctl enable-linger alice` on the host. Without lingering, Pullix stops when the user's last session ends.

## 4. Push a commit

On each poll Pullix fetches the remote, resolves `prodSpec` (and `testSpec` if configured), and runs `home-manager switch` for the selected commit. Successful and failed attempts are recorded in the state file, and a failed commit is not retried until its ref moves to a new commit.

If the deployed configuration changes Pullix's own user unit, Pullix detects `NeedDaemonReload` after the switch, records metrics and calls webhooks, and then replaces itself with a fresh process. See [How it works](../how-it-works.md).

## Next steps

- [Private repositories](../guides/private-repositories.md) — tokens, SSH keys, and self-hosted Git servers
- [Webhooks](../guides/webhooks.md) — notify external services on deployment results
- [Observability](../guides/observability.md) — export OTLP metrics and import the Grafana dashboard
- [Home Manager options reference](../reference/home-manager-options.md) — defaults and Home Manager-specific options
