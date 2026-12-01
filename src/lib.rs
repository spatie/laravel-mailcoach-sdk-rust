#![doc = include_str!("../README.md")]

use std::time::Duration;

use serde::{Serialize, de::DeserializeOwned};

mod automations;
mod campaigns;
mod email_lists;
mod error;
mod http;
pub mod models;
mod subscribers;
mod templates;
mod transactional;
mod transport;

#[cfg(feature = "laravel")]
mod provider;

pub use error::{ApiError, ApiErrorKind, ConfigError, Error};
pub use models::*;
#[cfg(feature = "laravel")]
pub use provider::{MailcoachConfig, service_provider};
pub use reqwest::Method;

use transport::Transport;

/// Reusable async Mailcoach client. Clones share the connection pool.
/// Requests do not follow redirects and are never automatically retried.
#[derive(Debug, Clone)]
pub struct Mailcoach {
    transport: Transport,
}

impl Mailcoach {
    /// Validates configuration without making an HTTP request.
    ///
    /// # Errors
    /// Returns [`Error::Config`] for an invalid token or endpoint, or [`Error::Transport`]
    /// if the HTTP client cannot be initialized.
    pub fn new(api_token: &str, endpoint: &str) -> Result<Self, Error> {
        Self::with_timeout(api_token, endpoint, Duration::from_secs(30))
    }

    /// Constructs a client with a total timeout per HTTP request.
    ///
    /// # Errors
    /// Returns [`Error::Config`] for an invalid token, endpoint or zero timeout,
    /// or [`Error::Transport`] if the HTTP client cannot be initialized.
    pub fn with_timeout(api_token: &str, endpoint: &str, timeout: Duration) -> Result<Self, Error> {
        Ok(Self {
            transport: Transport::new(api_token, endpoint, timeout)?,
        })
    }

    /// Uses a dedicated native HTTP client, including Laravel's HTTP fakes and tracing.
    /// Sending requests requires an active application scope. Redirects and retries are disabled.
    ///
    /// # Errors
    /// Returns [`Error::Config`] for an invalid token, endpoint or zero timeout.
    #[cfg(feature = "laravel")]
    pub fn with_laravel(api_token: &str, endpoint: &str, timeout: Duration) -> Result<Self, Error> {
        Ok(Self {
            transport: Transport::laravel(api_token, endpoint, timeout)?,
        })
    }

    /// Normalized API base, ending in `/api/`.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        self.transport.endpoint()
    }

    async fn list<T: DeserializeOwned>(
        &self,
        path: &[&str],
        options: &ListOptions,
    ) -> Result<Page<T>, Error> {
        let mut url = self.transport.url(path)?;
        options.append_query(&mut url);
        self.transport.json(Method::GET, url, None::<&()>).await
    }

    async fn resource<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &[&str],
        body: Option<&impl Serialize>,
    ) -> Result<T, Error> {
        let resource: models::Resource<T> = self
            .transport
            .json(method, self.transport.url(path)?, body)
            .await?;
        Ok(resource.data)
    }

    async fn action(
        &self,
        method: Method,
        path: &[&str],
        body: Option<&impl Serialize>,
    ) -> Result<(), Error> {
        self.transport
            .empty(method, self.transport.url(path)?, body)
            .await
    }

    /// Fetches the next server link, preserving filters and ordering.
    /// Links outside the configured origin or API path are rejected before sending credentials.
    ///
    /// # Errors
    /// Returns an [`Error`] for an unsafe link, failed request, API rejection or invalid response JSON.
    pub async fn next_page<T: DeserializeOwned>(
        &self,
        page: &Page<T>,
    ) -> Result<Option<Page<T>>, Error> {
        self.link_page(page.links.next.as_deref()).await
    }

    /// Fetches the previous server link with the same credential safety checks as the next page.
    ///
    /// # Errors
    /// Returns an [`Error`] for an unsafe link, failed request, API rejection or invalid response JSON.
    pub async fn previous_page<T: DeserializeOwned>(
        &self,
        page: &Page<T>,
    ) -> Result<Option<Page<T>>, Error> {
        self.link_page(page.links.prev.as_deref()).await
    }

    async fn link_page<T: DeserializeOwned>(
        &self,
        link: Option<&str>,
    ) -> Result<Option<Page<T>>, Error> {
        let Some(link) = link else { return Ok(None) };
        self.transport
            .json(
                Method::GET,
                self.transport.pagination_url(link)?,
                None::<&()>,
            )
            .await
            .map(Some)
    }
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
