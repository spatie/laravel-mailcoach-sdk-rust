---
title: Introduction
weight: 1
---

Create subscribers and newsletter drafts, and read paginated campaign data from Mailcoach.

```rust
# use spatie_mailcoach_sdk::Mailcoach;
# fn main() -> Result<(), spatie_mailcoach_sdk::Error> {
let client = Mailcoach::new("example-token", "https://example.mailcoach.app")?;
assert_eq!(client.endpoint(), "https://example.mailcoach.app/api/");
# Ok(())
# }
```

Construction validates configuration without contacting the installation. HTTP operations are asynchronous and return typed errors. Unknown response fields remain available on resources through their `extra` map.

This is a private, unpublished package. Its documentation must remain private too.

Continue with [installation](installation-and-setup.md) and [usage](usage.md).
