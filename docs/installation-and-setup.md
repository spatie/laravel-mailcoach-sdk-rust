---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer. This private package is not published. Use a local path dependency:

```toml
[dependencies]
spatie-mailcoach-sdk = { path = "../laravel-mailcoach-sdk-rust" }
```

HTTP operations need a Tokio runtime. The default `laravel` feature uses the real `laravel-rust =0.1.0` crate. Disable default features to use the client without framework integration.

## Register the service

```rust
# #[cfg(feature = "laravel")]
# fn example() {
use spatie_mailcoach_sdk::MailcoachServiceProvider;

let app = laravel::Application::configure()
    .with_providers(|providers| {
        providers.add(MailcoachServiceProvider);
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
use spatie_mailcoach_sdk::{MailcoachConfig, MailcoachServiceProvider};

let app = laravel::Application::configure()
    .with_providers(|providers| { providers.add(MailcoachServiceProvider); })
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

Keep API tokens in application secrets, not source control. Use HTTPS for hosted and self-hosted installations outside local development.
