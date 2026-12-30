# Private repositories

Pullix needs two kinds of access to a private flake repository:

1. Its own Git fetch, to resolve `testSpec` and `prodSpec` into commit SHAs.
2. The `nix build` or `home-manager switch` command, which fetches the flake at the resolved commit.

Configure credentials for both. Secrets should be supplied at runtime through `environmentFile` or files outside the Nix store; avoid putting tokens directly in Nix options, where they end up in the world-readable Nix store.

## Supported repository types

`flakeRepo.type` determines how Pullix builds fetch and flake URLs.

| Type | `repo` format | `host` | Notes |
| --- | --- | --- | --- |
| `GitHub` | `owner/repo` | Optional | Defaults to `github.com`; built-in token support. |
| `GitLab` | `group/project` | Optional | Defaults to `gitlab.com`. |
| `SourceHut` | `~user/repo` | Optional | Defaults to `git.sr.ht`. |
| `GitHttps` | Full `https://...` URL | Ignored | Generic HTTPS Git URL. |
| `GitHttp` | Full `http://...` URL | Ignored | Plain HTTP; avoid unless necessary. |
| `GitSsh` | Full `ssh://git@host/owner/repo.git` URL | Ignored | Use URL form, not `git@host:owner/repo`. |
| `GitFile` | Absolute path to a local Git repository | Ignored | Only useful when the repository is already on the host. |
| `Git` | URL or path passed to Git | Ignored | Generic Git remote. |

The module's `type` enum also accepts `Mercurial`, `Tarball`, `File`, `Path`, and `Indirect`. Those are not supported by Pullix's fetch-and-resolve loop; polls fail with a Git fetch error if you select them. Use a Git-backed repository type.

## GitHub over HTTPS

For a private GitHub repository, create a token that can read the repository and add an environment file readable by the Pullix service:

```dotenv
GITHUB_TOKEN=ghp_your_token
NIX_CONFIG=access-tokens = github.com=ghp_your_token
```

- `GITHUB_TOKEN` (or `GH_TOKEN` if `GITHUB_TOKEN` is unset) is read by Pullix at startup and used for its own Git fetch. Pullix only offers this token to URLs containing `github.com`.
- `NIX_CONFIG` is inherited by `nix build` and `home-manager`, allowing the Nix flake fetcher to read `github.com` repositories.

Point the module at the file with a runtime path. Use a quoted string so Nix does not copy the secret into the store:

```nix
{
  services.pullix = {
    enable = true;
    # ...
    environmentFile = "/run/secrets/pullix.env";
    # With sops-nix, the same pattern is:
    # environmentFile = config.sops.secrets."pullix_env".path;
  };
}
```

The environment file is passed to systemd as an `EnvironmentFile`, so it uses systemd's `KEY=value` syntax rather than shell expansion. The service needs permission to read the file. For NixOS, the service runs as root; for Home Manager, it runs as your user.

Public repositories need no token.

## SSH keys

For SSH access, create a deploy key and add a passphrase file. The module exposes both paths on `services.pullix.privateKey`:

```nix
{
  services.pullix = {
    enable = true;

    privateKey = {
      path = "/run/secrets/pullix_deploy_key";
      passphrase_path = "/run/secrets/pullix_deploy_key_passphrase";
    };

    flakeRepo = {
      type = "GitSsh";
      repo = "ssh://git@github.com/your-user/private-config.git";
      prodSpec.ref = "main";
    };
  };
}
```

Quoted runtime paths keep the key material out of the Nix store; make sure the service can read both files. Prefer a full `ssh://git@host/path` URL for `GitSsh`. Pullix's flake command constructs `git+ssh://...` URLs, and the scp-style `git@host:path` form does not translate cleanly.

!!! warning "SSH access for Nix commands"

    `services.pullix.privateKey` supplies the key for Pullix's own Git fetch only. The `nix build` or `home-manager switch` process also fetches the flake, so the SSH identity must be available to that process too (for example through an SSH agent or the service user's SSH configuration). Alternatively, use HTTPS with `NIX_CONFIG` access tokens for the Nix side.

## Self-hosted Git servers

For GitHub Enterprise, self-hosted GitLab, or another host, set `host` with the `GitHub` or `GitLab` type:

```nix
services.pullix.flakeRepo = {
  type = "GitLab";
  host = "git.example.com";
  repo = "infra/nix-config";
  prodSpec.ref = "main";
};
```

Pullix fetches `https://git.example.com/infra/nix-config.git` and deploys it as a `git+https://...` flake URL.

For any other Git server, use `GitHttps` or `GitSsh` with the complete URL:

```nix
services.pullix.flakeRepo = {
  type = "GitHttps";
  repo = "https://git.example.com/infra/nix-config.git";
  prodSpec.ref = "main";
};
```

!!! note "HTTPS tokens on non-GitHub hosts"

    Built-in token authentication is only wired up for URLs containing `github.com`. For private GitLab or other hosts, use SSH keys or include credentials in a URL only if you understand the exposure risk; prefer SSH.

## Choosing refs

With a private repository, start with only `prodSpec` and a branch:

```nix
flakeRepo = {
  type = "GitHub";
  repo = "your-user/nixos-config";
  prodSpec.ref = "main";
};
```

Add `testSpec` when you want Pullix to deploy an ahead-of-prod test branch. Use `rev` only to pin a full commit SHA. See [How it works](../how-it-works.md) for the full decision rules.
