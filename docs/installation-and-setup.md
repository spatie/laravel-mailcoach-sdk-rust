---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer. This private package is not published. Use a local path dependency:

```toml
[dependencies]
spatie-laravel-mailcoach-sdk = { path = "../laravel-mailcoach-sdk-rust" }
```

HTTP operations need a Tokio runtime. The default `laravel` feature includes native framework registration and the private package-tools crate pinned to a reviewed revision. Disable default features to use the client without framework integration. Both modes use the `spatie_mailcoach_sdk` import name. CI must have a `SPATIE_GITHUB_TOKEN` repository secret with read access to `spatie/laravel-package-tools-rust` to resolve private Git dependencies.

## Register the service

```rust
# #[cfg(feature = "laravel")]
# fn example() {
use spatie_mailcoach_sdk::service_provider;

let app = laravel::Application::configure()
    .with_providers(|providers| {
        providers.add(service_provider());
    })
    .create();
# let _ = app;
# }
# #[cfg(feature = "laravel")]
# example();
```

Set `MAILCOACH_API_TOKEN` and `MAILCOACH_ENDPOINT` in your application environment. The endpoint accepts an installation root or an API base ending in `/api`. Application config callbacks can replace the provider defaults:

```rust
# #[cfg(feature = "laravel")]
# fn example() {
use spatie_mailcoach_sdk::{MailcoachConfig, service_provider};

let app = laravel::Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        config.set(MailcoachConfig {
            api_token: "example-token".into(),
            endpoint: "https://example.mailcoach.app".into(),
        });
    })
    .create();
# let _ = app;
# }
# #[cfg(feature = "laravel")]
# example();
```

The provider creates one shared client on first resolution. Controllers and jobs can receive `laravel::container::Inject<Mailcoach>`. Resolving invalid configuration returns a framework error; it does not create a dummy client or send an HTTP request.

Applications can replace the client using `.with_services(|services| { services.instance(custom_client); })`. Application bindings take precedence over the provider. The SDK defines no database models or queue jobs, and does not select a queue or database connection.

Keep API tokens in application secrets, not source control. Use HTTPS for hosted and self-hosted installations outside local development.
