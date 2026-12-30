# Pullix

Pullix is a pull-based deployment daemon for NixOS and Home Manager flakes. Instead of pushing changes from CI to your machines, each host runs Pullix, polls a Git repository, and activates the configuration found on its configured refs.

!!! note "Project status"

    Pullix is a small, early-stage project. Its interfaces and behaviour may change between releases.

<div class="grid cards" markdown>

-   **Get started on NixOS**

    Add the flake input and module, configure a repository, and let Pullix manage `nixos-rebuild` activations.

    [NixOS quick start](getting-started/nixos.md)

-   **Get started with Home Manager**

    Run Pullix as a user service and let it invoke `home-manager switch` for your home configuration.

    [Home Manager quick start](getting-started/home-manager.md)

-   **Understand how deployments work**

    Learn how refs are resolved, when test or prod is selected, and how deployment history is persisted.

    [How it works](how-it-works.md)

-   **Observe your fleet**

    Export metrics and traces over OTLP and import the bundled Grafana dashboard.

    [Observability guide](guides/observability.md)

</div>

## Deployment modes

Pullix has two deployment modes, selected by which module you import.

| Mode | Target configuration | Activation | State file |
| --- | --- | --- | --- |
| NixOS | `nixosConfigurations.<hostname>` | `switch-to-configuration test` or `switch` | `nixos_deployments.json` |
| Home Manager | `homeConfigurations."<username>@<hostname>"` | `home-manager switch` | `home_manager_deployments.json` |

For NixOS, `test` activates a configuration without making it the boot default, while `prod` activates it and makes it the boot default. For Home Manager, both stages run `home-manager switch`; the stage only records which configured ref was selected. See [How it works](how-it-works.md) for the decision rules.

## At a glance

- **Pull-based:** hosts fetch from the remote repository on a configurable polling interval.
- **Ref-driven:** configure a `testSpec` and/or `prodSpec` with a branch, tag, or pinned commit.
- **Stateful:** successes and failures are recorded in a local JSON file, so the same commit is not redeployed on every poll.
- **Observable:** optional OTLP/HTTP metrics and traces, plus an importable Grafana dashboard.
- **Configurable through Nix:** the NixOS and Home Manager modules generate the service configuration for you.

## Next steps

- Install Pullix on [NixOS](getting-started/nixos.md) or with [Home Manager](getting-started/home-manager.md).
- Read [How it works](how-it-works.md) before choosing your `testSpec` and `prodSpec`.
- Set up access to [private repositories](guides/private-repositories.md) and [webhooks](guides/webhooks.md) if you need them.
- Review the [NixOS options](reference/nixos-options.md) and [Home Manager options](reference/home-manager-options.md) reference.
