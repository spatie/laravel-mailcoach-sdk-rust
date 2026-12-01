# Changelog

All notable changes to `spatie-laravel-mailcoach-sdk` will be documented in this file.

## Unreleased

- Read SDK endpoints from `MAILCOACH_API_ENDPOINT`, not `MAILCOACH_ENDPOINT`, independently of mailer credentials.
- Replace `Error::InvalidInput(&str)` with `Error::Config(ConfigError)`, `Error::InvalidIdentifier` and `Error::InvalidApiUrl`. Zero request timeouts are rejected at construction.
- Add fluent page, page-size and sort options, and an executable guide to faking Mailcoach locally.
- Enforce pedantic Clippy for both framework and standalone builds; remove unused template setup steps from CI.
- Add email list and tag management, templates, automation mail and triggers, transactional mail and template sending, campaign sending and reports, and missing subscriber lifecycle actions.
- Add previous-page navigation and custom HTTP endpoints with origin/path validation.
- Accept serializable application request structs and preserve unknown response attributes.
- Rename the Cargo package to `spatie-laravel-mailcoach-sdk`, keeping the `spatie_mailcoach_sdk` import.
- Replace `MailcoachServiceProvider` with `service_provider()` backed by package tools. Standalone usage remains available without default features.
