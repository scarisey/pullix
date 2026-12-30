# NixOS quick start

This guide installs Pullix as a NixOS system service. The service runs as root, tracks refs in a remote Git repository, and deploys `nixosConfigurations.<hostname>` from that repository.

## Prerequisites

- A flake-based NixOS configuration with an entry in `nixosConfigurations`.
- A Git repository that contains your NixOS flake and that the host can fetch.
- The hostname of the configuration Pullix should deploy.

The repository containing the Pullix module and the repository Pullix deploys can be the same repository or two different ones.

## 1. Add the flake input and module

Add Pullix to your flake inputs and import the NixOS module:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    pullix.url = "github:scarisey/pullix";
  };

  outputs = { self, nixpkgs, pullix, ... }: {
    nixosConfigurations.foo = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./configuration.nix
        pullix.nixosModules.default
      ];
    };
  };
}
```

## 2. Configure the service

Enable `services.pullix` in your NixOS configuration and point `flakeRepo` at the repository to deploy:

```nix
{
  services.pullix = {
    enable = true;
    hostname = "foo";
    pollIntervalSecs = 30;

    flakeRepo = {
      type = "GitHub";
      repo = "your-user/nixos-config";
      prodSpec.ref = "main";
      testSpec.ref = "test";
    };
  };
}
```

`hostname` must match both the hostname of this machine and the key under `nixosConfigurations` in the deployed flake. Pullix builds:

```text
<flake>#nixosConfigurations.<hostname>.config.system.build.toplevel
```

The `flakeRepo` example above tracks two branches. You can also configure only one spec, use tags, or pin a full commit SHA with `rev`. See [How it works](../how-it-works.md) and the [NixOS options reference](../reference/nixos-options.md).

!!! tip "Private repositories"

    For a private repository, configure `environmentFile` with GitHub tokens or SSH credentials. Both Pullix's Git fetch and Nix need access to the repository. See [Private repositories](../guides/private-repositories.md).

## 3. Activate the service

Rebuild and switch your NixOS system:

```bash
sudo nixos-rebuild switch --flake .#foo
```

The module installs `systemd.services.pullix` and creates the state directory at `/var/lib/pullix`. Check that the service is running:

```bash
systemctl status pullix
```

## 4. Push a commit and watch it deploy

The first poll runs immediately after the service starts. On later polls, Pullix fetches the remote repository and compares the configured `testSpec` and `prodSpec`.

- With only `prodSpec.ref = "main"`, a new commit on `main` is built and activated with `switch-to-configuration switch`.
- With both specs, a commit on `test` that is ahead of `prod` is activated with `test`; once it is on the prod ref, it is activated with `switch`.
- Each processed commit is recorded in `/var/lib/pullix/nixos_deployments.json`. A failed commit is not retried until its ref moves to a different commit.

If an activation fails, the failure is recorded in the state file and details are written to `/var/lib/pullix/last_report.json`. See [Troubleshooting](../guides/troubleshooting.md).

## Next steps

- [Private repositories](../guides/private-repositories.md) — tokens, SSH keys, and self-hosted Git servers
- [Webhooks](../guides/webhooks.md) — send notifications after test/prod success or failure
- [Observability](../guides/observability.md) — export OTLP metrics and import the Grafana dashboard
- [NixOS options reference](../reference/nixos-options.md) — every module option
