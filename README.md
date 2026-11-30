# Work with the Mailcoach API from Rust

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-mailcoach-sdk-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-mailcoach-sdk-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/laravel-mailcoach-sdk-rust/blob/main/LICENSE.md)

Create subscribers, browse campaigns, fetch their web-view HTML, and create newsletter drafts using an async Rust client. Hosted Mailcoach and self-hosted API bases are supported.

This package is private and has `publish = false`. Do not publish its source or documentation.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-mailcoach-sdk-rust.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/laravel-mailcoach-sdk-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99 or newer and a Tokio runtime for HTTP operations. Use a local path dependency:

```toml
[dependencies]
spatie-mailcoach-sdk = { path = "../laravel-mailcoach-sdk-rust" }
```

## Usage

```rust,no_run
use spatie_mailcoach_sdk::{CreateSubscriber, ListOptions, Mailcoach};
# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Mailcoach::new(
    &std::env::var("MAILCOACH_API_TOKEN")?,
    "https://example.mailcoach.app",
)?;

let subscriber = client
    .create_subscriber("audience-list-uuid", &CreateSubscriber::new("reader@example.com"))
    .await?;

let mut page = client.campaigns(&ListOptions::default()).await?;
loop {
    for campaign in &page.data {
        println!("{}: {}", campaign.uuid, campaign.name);
    }
    let Some(next) = client.next_page(&page).await? else { break };
    page = next;
}
# let _ = subscriber;
# Ok(())
# }
```

The example compiles but does not run in doctests because it needs credentials and creates a subscriber. All HTTP tests use synthetic local fixtures.

Pass either an installation root or an API base ending in `/api`. Self-hosted subdirectories such as `https://example.com/mailcoach/api` are preserved. Use HTTPS outside local development. Tokens are sent as bearer credentials and redacted from client debug output.

The default `laravel` feature supplies `MailcoachConfig` and `MailcoachServiceProvider` using `laravel-rust =0.1.0`. Set `default-features = false` for the standalone client. See [installation](docs/installation-and-setup.md) and the [usage guide](docs/usage.md).

## Failures and safety

`Error` distinguishes invalid configuration, transport failures, invalid successful JSON, and HTTP API failures. `ApiError` retains the HTTP status, typed category, validation messages, original body, and `Retry-After` header. Bodies can contain personal data; do not log them indiscriminately.

Requests time out after 30 seconds by default. Redirects are not followed. Pagination links must stay on the configured origin and inside its API path. The SDK does not retry requests automatically. Creating a campaign only creates a draft; no sending or scheduling operation is exposed.

The typed API covers subscriber creation, lookup, pagination, tags and subscription-state changes, plus campaign pagination, details and draft creation. It does not claim to cover every Mailcoach endpoint.

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](https://github.com/spatie/laravel-mailcoach-sdk-rust/blob/main/docs/testing.md). The README and Markdown guides are tested by rustdoc, including setup on hidden `# ` lines.

## Changelog

See [CHANGELOG.md](https://github.com/spatie/laravel-mailcoach-sdk-rust/blob/main/CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](https://github.com/spatie/laravel-mailcoach-sdk-rust/blob/main/CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](https://github.com/spatie/laravel-mailcoach-sdk-rust/blob/main/SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-mailcoach-sdk-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/laravel-mailcoach-sdk-rust/blob/main/LICENSE.md).
