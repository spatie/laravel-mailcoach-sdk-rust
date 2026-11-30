---
title: Testing
weight: 5
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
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

The HTTP tests start loopback fixture servers and check methods, paths, authentication, JSON payloads, pagination, errors and timeouts. Automation CRUD, automation triggers, multiple campaign test recipients, filter encoding, and rate-limit cases are ported from the PHP suite. Every resource endpoint has a loopback contract check. Provider tests use `#[laravel::test]` and check native singleton resolution, environment defaults, application config, binding overrides, and lazy errors. The SDK uses reqwest, so its HTTP fake is a loopback server rather than the framework HTTP client's fake. No real API credentials are needed and no production API requests are made.

`publish = false` prevents publication. Registry package verification is not a delivery step for this Git-dependent crate; CI compiles and tests its source directly. CI can fetch the public package-tools dependency without credentials. When `SPATIE_GITHUB_TOKEN` is configured, it is used for authenticated dependency reads.
