---
title: Introduction
weight: 1
---

Manage email lists, subscribers, campaigns, templates, automation mail and transactional mail through the Mailcoach API.

```rust
# use spatie_mailcoach_sdk::Mailcoach;
# fn main() -> Result<(), spatie_mailcoach_sdk::Error> {
let client = Mailcoach::new("example-token", "https://example.mailcoach.app")?;
assert_eq!(client.endpoint(), "https://example.mailcoach.app/api/");
# Ok(())
# }
```

Construction validates configuration without contacting the installation. HTTP operations are asynchronous and return typed errors. Unknown response fields remain available on resources through their `extra` map.

Install [`spatie-laravel-mailcoach-sdk` 0.1.0 from crates.io](https://crates.io/crates/spatie-laravel-mailcoach-sdk).

Continue with [installation](installation-and-setup.md) and [usage](usage.md).
