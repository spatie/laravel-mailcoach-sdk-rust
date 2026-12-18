# Changelog

All notable changes to `spatie-laravel-mailcoach-sdk` will be documented in this file.

## 0.1.5 - Unreleased

- Require Package Tools >=0.1.10, <1.0 and Laravel Rust >=0.3.0, <1.0 when the `laravel` feature is enabled. Laravel Rust 0.1 and 0.2 are no longer supported; standalone clients still work without default features.
- Use `Package<MailcoachConfig>` internally so nested package providers have distinct identities. The public `impl ServiceProvider` return type is unchanged.
- Test Laravel Rust 0.3, 0.4 and latest without older Package Tools pins.

## 0.1.4 - 2026-12-07

- Require serde_json 1.0.157 or later to address RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.1.3 - Unreleased

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## 0.1.2 - 2026-12-01

- Create every provider test application with native testing defaults, preserve them when setting fixture variables, and verify that invalid SDK settings do not fail application boot.
- Document explicit provider registration, individual config overrides and lazy binding replacements in the README and v1 guides. Native and standalone client APIs are unchanged.

## 0.1.1 - 2026-12-01

- Add `Mailcoach::with_laravel` and use its dedicated native HTTP client in the provider, including Laravel HTTP fakes, logging and tracing.
- Keep `new`, `with_timeout` and no-default-features builds standalone. Native requests require an application scope and return `Error::LaravelTransport` on transport failures.
- Preserve API error bodies, timeouts, endpoint customization and single-attempt writes without redirects.
- Add native fake and loopback coverage for reads, sends, failures, redirects and timeouts.

## 0.1.0

- Read SDK endpoints from `MAILCOACH_API_ENDPOINT`, not `MAILCOACH_ENDPOINT`, independently of mailer credentials.
- Replace `Error::InvalidInput(&str)` with `Error::Config(ConfigError)`, `Error::InvalidIdentifier` and `Error::InvalidApiUrl`. Zero request timeouts are rejected at construction.
- Add fluent page, page-size and sort options, and an executable guide to faking Mailcoach locally.
- Enforce pedantic Clippy for both framework and standalone builds; remove unused template setup steps from CI.
- Add email list and tag management, templates, automation mail and triggers, transactional mail and template sending, campaign sending and reports, and missing subscriber lifecycle actions.
- Add previous-page navigation and custom HTTP endpoints with origin/path validation.
- Accept serializable application request structs and preserve unknown response attributes.
- Rename the Cargo package to `spatie-laravel-mailcoach-sdk`, keeping the `spatie_mailcoach_sdk` import.
- Replace `MailcoachServiceProvider` with `service_provider()` backed by package tools. Standalone usage remains available without default features.
