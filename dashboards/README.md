# Pullix Grafana Dashboard

[`pullix.json`](pullix.json) is an importable Grafana dashboard for Pullix deployments.

- [Observability and dashboard guide](https://scarisey.github.io/pullix/guides/observability/) — OTLP endpoint setup, resource attributes, and import steps
- [Metrics reference](https://scarisey.github.io/pullix/reference/metrics/) — every exported metric, label, and value
- [Troubleshooting](https://scarisey.github.io/pullix/guides/troubleshooting/) — missing telemetry and collector checks

In Grafana, open **Dashboards → New → Import**, upload `pullix.json`, and select the Prometheus datasource when prompted. The dashboard exposes `deployment_type`, `job`, and `instance` variables and has separate status views for NixOS and Home Manager.
