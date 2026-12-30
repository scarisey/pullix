# Webhooks

Pullix can call an HTTP endpoint after each deployment attempt. A webhook fires for the stage that was attempted and whether it succeeded or failed.

## Events

Configure any combination of these options under `services.pullix.webhooks`:

| Option | Called when |
| --- | --- |
| `onTestSuccess` | A test deployment succeeds. |
| `onTestFailure` | A test deployment fails. |
| `onProdSuccess` | A prod deployment succeeds. |
| `onProdFailure` | A prod deployment fails. |

Webhooks run after the deployment state, metrics, and alignment metrics have been updated. They run before Pullix performs a self-restart. A poll that performs no deployment does not call any webhook. The initial empty state does not call a webhook.

!!! info "Home Manager stages"

    Home Manager deployments also use `test` and `prod` webhook events. Both stages run `home-manager switch`, so `onTestSuccess` means a `home-manager switch` from the test ref succeeded, not that a temporary activation was rolled back.

## Configuration

Each event takes the same webhook submodule:

```nix
{
  services.pullix.webhooks = {
    onProdSuccess = {
      url = "https://hooks.example.com/deploy";
      method = "POST";
      headers = [
        "Content-Type: application/json"
        "Authorization: Bearer <WEBHOOK_TOKEN>"
      ];
      data = ''{"message":"Pullix completed a prod deployment"}'';
    };

    onProdFailure = {
      url = "https://hooks.example.com/deploy?id=<CHANNEL_ID>";
      method = "POST";
      headers = [
        "Content-Type: application/json"
        "Authorization: Bearer <WEBHOOK_TOKEN>"
      ];
      data = ''{"message":"Pullix prod deployment failed"}'';
    };
  };

  services.pullix.environmentFile = "/run/secrets/pullix.env";
}
```

The environment file might contain:

```dotenv
WEBHOOK_TOKEN=secret-token
CHANNEL_ID=123456
```

## Request fields

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `url` | `str` | required | Target URL. May contain `<VAR>` placeholders. |
| `method` | `GET`, `POST`, `PUT`, or `DELETE` | `POST` | HTTP method. |
| `headers` | list of `str` | `[]` | Header lines in `"Name: value"` form. May contain `<VAR>` placeholders. |
| `data` | `null` or `str` | `null` | Request body. Only sent for `POST` requests. May contain `<VAR>` placeholders. |

Pullix adds a `User-Agent: pullix/<version>` header by default. A `User-Agent` entry in `headers` overrides it.

## Environment placeholders

In `url`, `headers`, and `data`, sequences of the form `<VAR_NAME>` are replaced with the value of the corresponding environment variable. Variable names must start with an ASCII letter and contain only uppercase ASCII letters, digits, and underscores.

- Placeholders are expanded once when Pullix starts.
- If a referenced variable is missing, Pullix fails to start; make sure every placeholder is defined in the service environment.
- Angle-bracket expressions that do not match a valid variable name are left unchanged.
- Only environment substitution is performed. Pullix does not interpolate commit SHAs, stages, or outcomes into the body; encode static messages per event and use the event-specific options to route them.

For header lines, the name and value are split at the first colon and surrounding whitespace is trimmed.

## Secret handling

The NixOS and Home Manager modules generate a TOML configuration in the Nix store, which is readable by local users. Do not place tokens, webhook URLs containing secrets, or credentials directly in Nix options. Store them in the service environment and reference them with `<VAR>` placeholders.

The environment file itself must be readable by the Pullix service user.

## Delivery and failures

- A webhook succeeds when the endpoint returns a 2xx HTTP status.
- Network errors and non-2xx responses are logged, but they do not fail the deployment, revert the state change, or stop future polls.
- Pullix sends each matching webhook once. There is no retry queue.
- Supported methods are `GET`, `POST`, `PUT`, and `DELETE`; any body in `data` is ignored for methods other than `POST`.
