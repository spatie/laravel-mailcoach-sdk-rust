---
title: Usage
weight: 4
---

## Add a subscriber

```rust,no_run
# use spatie_mailcoach_sdk::{CreateSubscriber, Mailcoach};
# async fn example(client: &Mailcoach) -> Result<(), spatie_mailcoach_sdk::Error> {
let subscriber = client
    .create_subscriber("list-uuid", &CreateSubscriber::new("reader@example.com"))
    .await?;

println!("{}", subscriber.uuid);
# Ok(())
# }
```

`CreateSubscriber` also accepts names, tags, custom attributes, `strict`, and `skip_confirmation`. Unset options are omitted. The SDK does not bypass double opt-in by default.

`find_by_email(list_uuid, email)` returns `None` only for an empty successful result. It preserves plus signs and other query characters. Authentication, validation and connection failures remain errors. `subscriber(uuid)` retrieves a record directly. `subscribers(list_uuid, options)` returns a page.

`unsubscribe_subscriber`, `resubscribe_subscriber`, `add_subscriber_tags`, and `remove_subscriber_tags` each send one request and accept empty successful responses. They never create a missing subscriber implicitly. Tag addition preserves existing tags; removal affects only the supplied tags. The caller must decide when resubscription is appropriate.

## Read all campaign pages

```rust,no_run
# use spatie_mailcoach_sdk::{ListOptions, Mailcoach};
# async fn example(client: &Mailcoach) -> Result<(), spatie_mailcoach_sdk::Error> {
let options = ListOptions {
    sort: Some("-sent".into()),
    ..ListOptions::default().filter("status", "sent")
};
let mut page = client.campaigns(&options).await?;

loop {
    for campaign in &page.data {
        let details = client.campaign(&campaign.uuid).await?;
        println!("{}", details.webview_html.as_deref().unwrap_or(""));
    }
    let Some(next) = client.next_page(&page).await? else { break };
    page = next;
}
# Ok(())
# }
```

`ListOptions` accepts `page`, `per_page`, `sort`, and server filter names. Filters use the `filter[name]` convention and are URL-encoded once. Allowed filters and sorts depend on the endpoint and Mailcoach version. Unset values use server defaults.

`Page` exposes `data`, `links`, and `meta`. `next_page` follows the server's absolute, root-relative, or API-base-relative next URL, preserving its query parameters. A missing next link ends iteration. Links outside the configured origin or API path fail before credentials are sent. Fix a self-hosted installation's public URL configuration if it returns links on a different origin.

Campaign status is a string so new statuses remain readable. Timestamps remain server strings rather than imposing a date format on different installations. Nullable HTML and timestamp fields use `Option<String>`. Additional resource fields are retained in `extra`.

## Create a newsletter draft

```rust,no_run
# use spatie_mailcoach_sdk::{CreateCampaign, Mailcoach};
# async fn example(client: &Mailcoach) -> Result<(), spatie_mailcoach_sdk::Error> {
let draft = CreateCampaign {
    subject: Some("Newsletter #13".into()),
    from_email: Some("writer@example.com".into()),
    from_name: Some("Writer".into()),
    template_uuid: Some("template-uuid".into()),
    fields: [
        ("title".into(), serde_json::json!("Newsletter #13")),
        ("content".into(), serde_json::json!("# News\n\nHello from Rust.")),
    ].into(),
    ..CreateCampaign::new("Newsletter #13", "list-uuid")
};
let campaign = client.create_campaign(&draft).await?;
# let _ = campaign;
# Ok(())
# }
```

Use `html` instead of template fields when supplying HTML directly. The installation validates template fields and sender settings. Creating a campaign does not send or schedule it. This SDK has no send or schedule method.

## Handle failures

```rust,no_run
# use spatie_mailcoach_sdk::{ApiErrorKind, Error, Mailcoach};
# async fn example(client: &Mailcoach) -> Result<(), Error> {
match client.campaign("campaign-uuid").await {
    Ok(campaign) => println!("{}", campaign.name),
    Err(Error::Api(error)) if error.kind == ApiErrorKind::NotFound => {
        println!("Campaign no longer exists");
    }
    Err(error) => return Err(error),
}
# Ok(())
# }
```

API errors retain their status, classification, message, field validation errors, original body bytes and optional `Retry-After`. The header can contain seconds or an HTTP date. Error display includes only the status; debug output includes the body and may expose personal data.

Connection and timeout failures use `Error::Transport`. Invalid successful JSON uses `Error::Decode`, rather than silently returning empty records. The SDK does not retry requests or follow redirects. If a write times out, its server-side outcome may be unknown. Do not retry a subscriber or draft creation blindly.

Requests have a 30-second total timeout. Use `Mailcoach::with_timeout(token, endpoint, duration)` to change it. Cloning a client shares its connection pool.

The HTTP examples compile but do not execute in doctests. The integration suite executes these workflows against synthetic local HTTP responses, never a production account.
