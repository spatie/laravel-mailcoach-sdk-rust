use std::fmt;

use laravel::{
    config::{Config, Env},
    container::Registrar,
    foundation::ServiceProvider,
};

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
/// Defaults read `MAILCOACH_API_TOKEN` and `MAILCOACH_ENDPOINT`. Application config
/// can replace [`MailcoachConfig`] before registration. Invalid settings fail on
/// service resolution rather than producing an unusable client.
#[derive(Debug, Clone, Copy, Default)]
pub struct MailcoachServiceProvider;

impl ServiceProvider for MailcoachServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(MailcoachConfig {
            api_token: env.get("MAILCOACH_API_TOKEN").unwrap_or_default(),
            endpoint: env.get("MAILCOACH_ENDPOINT").unwrap_or_default(),
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app| async move {
            let config = app.config().section::<MailcoachConfig>();
            Mailcoach::new(&config.api_token, &config.endpoint)
                .map_err(|error| laravel::Error::new(500, error))
        });
    }
}
