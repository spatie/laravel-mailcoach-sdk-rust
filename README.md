# Work with the Mailcoach API from Rust

Manage Mailcoach email lists, subscribers, campaigns and transactional mail using an async client. Connect to hosted Mailcoach or your self-hosted installation.

```rust,no_run
use spatie_mailcoach_sdk::{CreateSubscriber, Mailcoach};
# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Mailcoach::new(
    &std::env::var("MAILCOACH_API_TOKEN")?,
    "https://example.mailcoach.app",
)?;

let subscriber = client
    .create_subscriber("audience-list-uuid", &CreateSubscriber::new("reader@example.com"))
    .await?;
# let _ = subscriber;
# Ok(())
# }
```

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-mailcoach-sdk-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-mailcoach-sdk-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-mailcoach-sdk-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-mailcoach-sdk
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All Contributors](https://github.com/spatie/laravel-mailcoach-sdk-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
