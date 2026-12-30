# Pullix

Pullix is a pull-based deployment daemon for NixOS and Home Manager flakes. Each host runs Pullix, polls a Git repository, and activates the configuration found on the configured refs.

> Pullix is an early-stage project. Interfaces and behaviour may change.

**Full documentation:** [https://scarisey.github.io/pullix/](https://scarisey.github.io/pullix/)

## Quick start (NixOS)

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

Enable and configure the service in your NixOS configuration:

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

    # Optional: tokens for private repositories.
    environmentFile = "/run/secrets/pullix.env";
  };
}
```

Rebuild with `sudo nixos-rebuild switch --flake .#foo`. Pullix deploys `nixosConfigurations.foo` from the configured repository. See the [NixOS quick start](https://scarisey.github.io/pullix/getting-started/nixos/) for details.

## Quick start (Home Manager)

Pullix also ships a Home Manager module that runs as a user service and invokes `home-manager switch`:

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
    environmentFile = "/run/secrets/pullix.env";
  };
}
```

Pullix deploys `homeConfigurations."<username>@<hostname>"` with `home-manager switch`. Enable lingering for the user so the service runs without an active login session. See the [Home Manager quick start](https://scarisey.github.io/pullix/getting-started/home-manager/).

## What Pullix does

1. **Polling:** at a configurable interval, Pullix loads its state and fetches all refs from the configured remote repository.
2. **Ref resolution:** it resolves a `testSpec` and/or `prodSpec` (branch, tag, or pinned commit SHA) and computes their commit distance.
3. **Deployment decision:** if test is ahead of prod, the test commit is deployed; if prod is ahead of or equal to test, the prod commit is deployed. If only one ref resolves, that ref is used. A commit already recorded for a stage (including a failed one) is skipped until the ref moves.
4. **Activation:**
   - NixOS test runs `switch-to-configuration test` (activated, not boot default); prod runs `switch` (activated and boot default).
   - Home Manager runs `home-manager switch` for both test and prod. The stage only records which ref was selected.
5. **State:** deployment history is stored in a local JSON file so already-processed commits are not redeployed across restarts.

## Documentation

- [Home](https://scarisey.github.io/pullix/)
- [How it works](https://scarisey.github.io/pullix/how-it-works/)
- [Private repositories](https://scarisey.github.io/pullix/guides/private-repositories/)
- [Webhooks](https://scarisey.github.io/pullix/guides/webhooks/)
- [Observability and Grafana dashboard](https://scarisey.github.io/pullix/guides/observability/)
- [Troubleshooting](https://scarisey.github.io/pullix/guides/troubleshooting/)
- [NixOS options](https://scarisey.github.io/pullix/reference/nixos-options/) and [Home Manager options](https://scarisey.github.io/pullix/reference/home-manager-options/)
- [Metrics reference](https://scarisey.github.io/pullix/reference/metrics/)

The importable dashboard is at [`dashboards/pullix.json`](dashboards/pullix.json).

## Development

This repository uses [devenv](https://devenv.sh/) and Nix. Enter the development shell with `devenv shell`, then run:

```bash
cargo test
mkdocs serve      # preview the documentation at http://127.0.0.1:8000/pullix/
nix build .#docs  # build the exact site deployed to GitHub Pages
```

See [Contributing](https://scarisey.github.io/pullix/contributing/) for more details.

## License

Apache-2.0. See [LICENSE.md](LICENSE.md).
