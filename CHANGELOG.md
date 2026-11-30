# Changelog

All notable changes to `spatie-laravel-mailcoach-sdk` will be documented in this file.

## Unreleased

- Add email list and tag management, templates, automation mail and triggers, transactional mail and template sending, campaign sending and reports, and missing subscriber lifecycle actions.
- Add previous-page navigation and custom HTTP endpoints with origin/path validation.
- Accept serializable application request structs and preserve unknown response attributes.
- Rename the Cargo package to `spatie-laravel-mailcoach-sdk`, keeping the `spatie_mailcoach_sdk` import.
- Replace `MailcoachServiceProvider` with `service_provider()` backed by private package tools. Standalone usage remains available without default features.
