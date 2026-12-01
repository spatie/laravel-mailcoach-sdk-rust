---
title: Testing
weight: 5
---

## Native HTTP fake

Clients resolved from `service_provider()` and clients constructed with `Mailcoach::with_laravel` use Laravel's HTTP fake. Run them inside the application's scope. This example uses synthetic Mailcoach data for a `spatie.be` installation and never contacts that host:

```rust
# #[cfg(feature = "laravel")]
# fn example() {
# tokio::runtime::Runtime::new().unwrap().block_on(async {
use laravel::http::client;
use serde_json::json;
use spatie_mailcoach_sdk::Mailcoach;
use std::time::Duration;

let app = laravel::Application::configure()
    .for_testing(env!("CARGO_MANIFEST_DIR"))
    .create();
app.boot().await.unwrap();
app.scope(async || {
    let http = client::fake()
        .with("https://mailcoach.spatie.be/api/campaigns/newsletter", json!({
            "data": {"uuid":"newsletter", "name":"Spatie news", "status":"draft"}
        }))
        .prevent_stray_requests();
    let sdk = Mailcoach::with_laravel(
        "test-token", "https://mailcoach.spatie.be", Duration::from_secs(30),
    ).unwrap();

    assert_eq!(sdk.campaign("newsletter").await.unwrap().name, "Spatie news");
    http.assert_sent_count(1);
}).await;
# });
# }
# #[cfg(feature = "laravel")]
# example();
```

Use `client::failed_connection()` to test transport failures. A native transport failure is `Error::LaravelTransport`; HTTP rejections retain the same `Error::Api` fields as standalone mode. Fakes still execute retry logic, so request counts verify that a write is attempted only once.

## Standalone loopback fixtures

1. Add `wiremock = "0.6"` and Tokio with `macros` and `rt-multi-thread` to your dev dependencies.
2. Start an isolated loopback server and pass its URL to the client.
3. Assert the result and expected requests. No Mailcoach credentials are needed.

```rust
use serde_json::json;
use spatie_mailcoach_sdk::Mailcoach;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::{method, path, header}};

# tokio::runtime::Runtime::new().unwrap().block_on(async {
let server = MockServer::start().await;
Mock::given(method("GET"))
    .and(path("/api/campaigns/newsletter"))
    .and(header("authorization", "Bearer test-token"))
    .respond_with(ResponseTemplate::new(200).set_body_json(json!({
        "data": {"uuid": "newsletter", "name": "Rust news", "status": "draft"}
    })))
    .expect(1)
    .mount(&server).await;

let client = Mailcoach::new("test-token", &server.uri()).unwrap();
let campaign = client.campaign("newsletter").await.unwrap();

assert_eq!(campaign.name, "Rust news");
# });
```

`Mailcoach::new` and `Mailcoach::with_timeout` use standalone Reqwest, so the framework HTTP fake does not intercept them. Always use the loopback server URL for those constructors in tests. Mailcoach's `fake` payload option still contacts its server and must not be used as a local fake.

## Quality checks

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo test --locked --all-targets --no-default-features
cargo test --locked --doc --no-default-features
cargo doc --locked --no-deps --all-features
```

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands. In POSIX shells, prefix each command with `RUSTDOCFLAGS='-D warnings'`. In PowerShell, first run `$env:RUSTDOCFLAGS = '-D warnings'`.

README.md and all Markdown pages in docs/ participate in rustdoc tests. Setup lines prefixed with `# ` compile and execute but are hidden in rendered rustdoc. Assertions check the examples' results.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo +1.99.0 test --locked --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

CI runs stable checks on Linux, macOS and Windows, and the MSRV and audit checks on Linux. An audit requires access to the RustSec advisory database.

The HTTP tests start loopback fixture servers and check methods, paths, authentication, JSON payloads, pagination, errors and timeouts. Every resource endpoint has a loopback contract check. Provider tests use `#[laravel::test]` and check singleton resolution, isolated SDK environment defaults, application config, binding overrides and lazy errors. No real API credentials are needed and no production API requests are made.

Provider tests share a `configure() -> laravel::foundation::ApplicationBuilder` helper that calls `Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))` and registers the provider. Each test creates its own application; no booted application is shared. This supplies testing mode, a fresh encryption key and in-memory defaults for unset services. Tests with invalid SDK settings boot successfully and fail only when resolving `Mailcoach`.

Set fixture variables with `with_env` or `with_envs`. Calling `replace_env` after `for_testing` discards its testing environment and generated defaults.

Run `cargo package --locked` to verify a local archive without publishing it. No GitHub token is needed to install the dependencies.
