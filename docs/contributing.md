# Contributing

Pullix is a Rust project with a Nix flake and a devenv-based development shell. Documentation lives in `docs/` and is built with MkDocs Material.

## Development environment

With [devenv](https://devenv.sh/) and direnv installed, entering the repository sets up the environment automatically. Otherwise:

```bash
devenv shell
```

The shell provides the Rust toolchain and the documentation tools (`mkdocs` with the Material theme).

## Building and testing

Run the Rust test suite:

```bash
cargo test
```

Format Rust and Nix code before submitting changes:

```bash
cargo fmt
nix fmt
```

## Working on the docs

Start a live preview from the repository root:

```bash
mkdocs serve
```

MkDocs prints the local URL to open. Edit files in `docs/` and update the navigation in `mkdocs.yml` when adding or moving pages.

Build the exact static site that CI deploys:

```bash
nix build .#docs
```

The site output is available at `result/`. The build runs with `--strict`, so broken internal links, invalid navigation entries, and MkDocs warnings fail the build.

## Documentation structure

- `docs/getting-started/` — installation guides for NixOS and Home Manager
- `docs/how-it-works.md` — polling, ref resolution, decisions, activation, and state
- `docs/guides/` — private repositories, webhooks, observability, troubleshooting
- `docs/reference/` — module options and metrics
- `dashboards/pullix.json` — importable Grafana dashboard, linked from the docs

Keep module option descriptions in sync with `nix/nixos-module.nix` and `nix/hm-module.nix` when options or defaults change. The docs are intentionally curated rather than generated, so code and module changes that affect behaviour should include a docs update.

## Deployment

The `Documentation` GitHub Actions workflow builds the site on pull requests and deploys it to GitHub Pages on pushes to `main` that touch docs-related files (or a manual run on `main`). It uses the official Pages actions and needs the repository's Pages source set to **GitHub Actions**.
