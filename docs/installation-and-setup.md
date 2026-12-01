---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer. This package is not published to crates.io. Use a local path dependency:

```toml
[dependencies]
spatie-laravel-mailcoach-sdk = { path = "../laravel-mailcoach-sdk-rust" }
```

HTTP operations need a Tokio runtime. The default `laravel` feature includes native framework registration and the package-tools crate pinned to a reviewed revision. Disable default features to use the client without framework integration. Both modes use the `spatie_mailcoach_sdk` import name. Public Git dependencies need no token. CI uses `SPATIE_GITHUB_TOKEN` for authenticated dependency reads only when configured.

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

Set the SDK environment variables:

- `MAILCOACH_API_TOKEN`: API bearer token.
- `MAILCOACH_API_ENDPOINT`: installation root or API base ending in `/api`.

The mailer's `MAILCOACH_TOKEN` and `MAILCOACH_DOMAIN` are never read by the SDK. Application config callbacks can replace the provider defaults:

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
