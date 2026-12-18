---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer. Install version 0.1.5 from crates.io:

```toml
[dependencies]
spatie-laravel-mailcoach-sdk = "0.1.5"
```

HTTP operations need a Tokio runtime. The default `laravel` feature requires `laravel-rust >=0.3.0, <1.0` and `spatie-laravel-package-tools >=0.1.10, <1.0` from crates.io. Laravel Rust 0.1 and 0.2 are no longer supported. Disable default features to use the client without framework integration. Both modes use the `spatie_mailcoach_sdk` import name. No GitHub token is needed to install the dependencies.

## Upgrade from 0.1.0

Version 0.1.1 changes the provider's transport despite its patch version:

- Send requests from provider-resolved clients inside a Laravel request, command or `app.scope(...)`. These clients now use native HTTP fakes and tracing.
- Handle `Error::LaravelTransport` for native connection and timeout failures. HTTP rejections keep their existing `Error::Api` fields. Update exhaustive matches on `Error` for the new variant.
- Direct `Mailcoach::new` and `Mailcoach::with_timeout` clients remain standalone, without an application-scope requirement. Their transport failures still use `Error::Transport`, and no-default-features mode still omits Laravel.

## Register the service

Add the provider in the consuming application's `src/app.rs`. Adding the Cargo dependency alone does not register it.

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

The provider creates one shared native HTTP client on first resolution. Controllers and jobs can receive `laravel::container::Inject<Mailcoach>`. Resolving invalid configuration returns a framework error; it does not create a dummy client or send an HTTP request.

The provider's client sends inside a Laravel request, command or `app.scope(...)`, using native HTTP fakes, redacted logging and tracing. For direct construction with a custom timeout, use `Mailcoach::with_laravel(token, endpoint, duration)`. Its dedicated pool disables redirects and all transport retries, including on writes. Application-wide HTTP client hooks do not change it.

`Mailcoach::new` and `Mailcoach::with_timeout` remain standalone Reqwest clients even when the `laravel` feature is enabled. They do not need an application scope and are not intercepted by native fakes. Disable default features to omit Laravel entirely:

```toml
[dependencies]
spatie-laravel-mailcoach-sdk = { version = "0.1.5", default-features = false }
```

Applications can replace the client using `.with_services(|services| { services.instance(custom_client); })`. Application bindings take precedence over the provider. The SDK defines no database models or queue jobs, and does not select a queue or database connection.

Use `config.section_mut::<MailcoachConfig>()` to change individual fields while retaining environment defaults. All package config callbacks run before application config; all package registrations run before application service callbacks, regardless of their position in the builder chain. Replacing `Mailcoach` skips the package's lazy factory, including its configuration validation. Boot does not resolve the client or contact Mailcoach.

Keep API tokens in application secrets, not source control. Use HTTPS for hosted and self-hosted installations outside local development.
