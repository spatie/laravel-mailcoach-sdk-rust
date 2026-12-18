use std::fmt;

use laravel::foundation::ServiceProvider;
use spatie_package_tools::Package;

use crate::Mailcoach;

/// Framework configuration for the Mailcoach service.
#[derive(Clone)]
pub struct MailcoachConfig {
    /// API bearer token. Debug output always redacts it.
    pub api_token: String,
    /// Installation root or API base URL.
    pub endpoint: String,
}

impl fmt::Debug for MailcoachConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailcoachConfig")
            .field("api_token", &"[REDACTED]")
            .field("endpoint", &self.endpoint)
            .finish()
    }
}

/// Registers a lazily constructed singleton [`Mailcoach`] in the framework container.
///
/// Defaults read `MAILCOACH_API_TOKEN` and `MAILCOACH_API_ENDPOINT`. Application config
/// can replace [`MailcoachConfig`] before registration. Invalid settings fail on
/// service resolution rather than producing an unusable client.
#[must_use]
pub fn service_provider() -> impl ServiceProvider {
    Package::<MailcoachConfig>::new("mailcoach-sdk")
        .config(|config, env| {
            config.set(MailcoachConfig {
                api_token: env.get("MAILCOACH_API_TOKEN").unwrap_or_default(),
                endpoint: env.get("MAILCOACH_API_ENDPOINT").unwrap_or_default(),
            });
        })
        .register(|app| {
            app.singleton(|app| async move {
                let config = app.config().section::<MailcoachConfig>();
                Mailcoach::with_laravel(
                    &config.api_token,
                    &config.endpoint,
                    std::time::Duration::from_secs(30),
                )
                .map_err(|error| laravel::Error::new(500, error))
            });
        })
}
