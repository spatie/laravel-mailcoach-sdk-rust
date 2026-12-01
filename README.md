# Work with the Mailcoach API from Rust

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-mailcoach-sdk-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-mailcoach-sdk-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/laravel-mailcoach-sdk-rust/blob/main/LICENSE.md)

Manage Mailcoach email lists, subscribers, campaigns, templates, automation mail and transactional mail using an async client. Hosted Mailcoach and self-hosted API bases are supported.

This package is installed from Git or a local checkout, not crates.io. It has `publish = false`.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-mailcoach-sdk-rust.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/laravel-mailcoach-sdk-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99 or newer and a Tokio runtime for HTTP operations. Use a local path dependency:

```toml
[dependencies]
spatie-laravel-mailcoach-sdk = { path = "../laravel-mailcoach-sdk-rust" }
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

The default `laravel` feature supplies `MailcoachConfig` and `service_provider()` using native framework registration and the package-tools crate. Set `default-features = false` for the standalone client. The import remains `spatie_mailcoach_sdk`. See [installation](docs/installation-and-setup.md) and the [usage guide](docs/usage.md).

Provider environment variables:

- `MAILCOACH_API_TOKEN`: API bearer token.
- `MAILCOACH_API_ENDPOINT`: installation root or API base URL.
- The SDK never reads the mailer's `MAILCOACH_TOKEN` or `MAILCOACH_DOMAIN`.

## Failures and safety

- `Error::Config(ConfigError)` distinguishes missing tokens, invalid header characters, invalid endpoints and zero timeouts without string matching.
- `Error::InvalidIdentifier` rejects blank identifiers and dot segments.
- `Error::InvalidApiUrl` rejects pagination and custom endpoint links outside the configured API base.
- `Error::Transport`, `Error::Decode` and `Error::Api` separate connection failures, invalid successful JSON and HTTP rejection.
- `ApiError` retains status, category, validation messages, body and `Retry-After`. Bodies can contain personal data; do not log them indiscriminately.

Requests time out after 30 seconds by default. Redirects are not followed. Pagination links must stay on the configured origin and inside its API path. The SDK does not retry requests automatically. Creating a campaign only creates a draft. Sending requires an explicit `send`, `send_test`, or `send_transaction_mail` call.

The client provides:

- Email list CRUD, list tags, and unsubscription by email.
- Subscriber CRUD, email lookup, confirmation, confirmation resend, resubscription, unsubscription, and tags.
- Campaign CRUD, test sends, sending, opens, clicks, bounces, and unsubscribes.
- Template CRUD and automation-mail CRUD with automation triggers.
- Transactional mail and template retrieval, plus named-template sending with attachments and replacements.
- Filters, ordering, page metadata, and forward/backward pagination.

Write methods accept any `Serialize` value, including application request structs and `serde_json::json!` objects. Resources retain unknown attributes in `extra`. Resource updates and deletes are explicit client methods, not hidden network calls attached to data objects.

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
