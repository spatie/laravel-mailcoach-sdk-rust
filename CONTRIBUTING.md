# Contributing

Please read [Spatie's contribution guidelines](https://github.com/spatie/.github/blob/main/CONTRIBUTING.md).

For Rust changes, run the commands in [docs/testing.md](docs/testing.md). Include a regression test for a bug fix and update the Markdown examples when changing the public API. Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/). Public types should implement `Debug`; fallible operations should return typed errors rather than panic on expected failures.

Keep Cargo.lock committed, including for this library, to make CI and advisory checks reproducible.

## API sources

The initial implementation was checked against `spatie/laravel-mailcoach-sdk` 1.6.0 (`6725248f866675e3d2774bf629a2fbccf454cef5`), `spatie/mailcoach-sdk-php` at `ff49312bed28f0fab9dc01ae4beedd751238bdbe`, and their HTTP tests. Application requirements came from `spatie/freek.dev` at `1ef00da4b032f18b1356adc1708cf0d12d4fa0c1`.

Mailcoach's [OpenAPI spec](https://www.mailcoach.app/api-spec/openapi.yaml) is also used by `spatie/mailcoach-cli` at `1afc985c478a18d51de39bb1ef32771c5e3a7920`. The snapshot inspected on 2026-11-30 was OpenAPI 3.0.3 with SHA-256 `fab92452782b8a1b613ace4b2ccf68447e1b6354b61aaeb6106babb801e48a1e`.

An actual generation trial with Progenitor 0.17.0 failed on the unmodified spec with `not yet implemented: more media types than expected for uploadImages: 2`. The spec's campaign request schema also omits the sender fields needed by the application. This package therefore uses handwritten resource methods and a shared transport, not generated code. Reevaluate generation if the spec or generator changes; the trial does not establish that every Rust generator is unsuitable.

Keep tests local. Do not use real API tokens or perform live subscriber or campaign operations to verify this package. This repository and its framework integration are private; do not publish code, documentation, or crates without explicit approval.
