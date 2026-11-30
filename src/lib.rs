#![doc = include_str!("../README.md")]

use std::time::Duration;

use reqwest::Method;
use serde::de::DeserializeOwned;

mod error;
pub mod models;
mod transport;

#[cfg(feature = "laravel")]
mod provider;

pub use error::{ApiError, ApiErrorKind, Error};
pub use models::{Campaign, CreateCampaign, CreateSubscriber, ListOptions, Page, Subscriber};
#[cfg(feature = "laravel")]
pub use provider::{MailcoachConfig, MailcoachServiceProvider};

use models::Resource;
use transport::Transport;

/// Reusable async Mailcoach client for hosted and self-hosted installations.
///
/// Clones share the connection pool. Requests have a 30-second timeout by default,
/// do not follow redirects, and are never automatically retried by this SDK.
#[derive(Debug, Clone)]
pub struct Mailcoach {
    transport: Transport,
}

impl Mailcoach {
    /// Connects to an installation root or an API base ending in `/api`.
    ///
    /// No HTTP request is made. Invalid URLs and blank/invalid tokens return
    /// [`Error::InvalidInput`]; HTTP client initialization can return [`Error::Transport`].
    pub fn new(api_token: &str, endpoint: &str) -> Result<Self, Error> {
        Self::with_timeout(api_token, endpoint, Duration::from_secs(30))
    }

    /// Constructs a client with a total timeout per HTTP request.
    /// Returns the same configuration errors as [`Self::new`].
    pub fn with_timeout(api_token: &str, endpoint: &str, timeout: Duration) -> Result<Self, Error> {
        Ok(Self {
            transport: Transport::new(api_token, endpoint, timeout)?,
        })
    }

    /// Normalized API base, ending in `/api/`.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        self.transport.endpoint()
    }

    /// Lists one page of campaigns using the server's default ordering unless supplied.
    /// Returns configuration, transport, HTTP, or JSON decoding errors.
    pub async fn campaigns(&self, options: &ListOptions) -> Result<Page<Campaign>, Error> {
        let mut url = self.transport.url(&["campaigns"])?;
        url.query_pairs_mut().extend_pairs(options.query());
        self.transport.json(Method::GET, url, None::<&()>).await
    }

    /// Fetches full campaign details, including its available web-view HTML.
    /// Returns configuration, transport, HTTP, or JSON decoding errors.
    pub async fn campaign(&self, uuid: &str) -> Result<Campaign, Error> {
        let resource: Resource<Campaign> = self
            .transport
            .json(
                Method::GET,
                self.transport.url(&["campaigns", uuid])?,
                None::<&()>,
            )
            .await?;
        Ok(resource.data)
    }

    /// Creates a draft; this operation never sends or schedules a campaign.
    /// Returns configuration, transport, HTTP (including validation), or decoding errors.
    pub async fn create_campaign(&self, attributes: &CreateCampaign) -> Result<Campaign, Error> {
        let resource: Resource<Campaign> = self
            .transport
            .json(
                Method::POST,
                self.transport.url(&["campaigns"])?,
                Some(attributes),
            )
            .await?;
        Ok(resource.data)
    }

    /// Lists subscribers in an audience list.
    /// Returns configuration, transport, HTTP, or JSON decoding errors.
    pub async fn subscribers(
        &self,
        list_uuid: &str,
        options: &ListOptions,
    ) -> Result<Page<Subscriber>, Error> {
        let mut url = self
            .transport
            .url(&["email-lists", list_uuid, "subscribers"])?;
        url.query_pairs_mut().extend_pairs(options.query());
        self.transport.json(Method::GET, url, None::<&()>).await
    }

    /// Looks up an email without changing its subscription state.
    /// Returns `None` only when the successful collection is empty; API failures propagate.
    pub async fn find_by_email(
        &self,
        list_uuid: &str,
        email: &str,
    ) -> Result<Option<Subscriber>, Error> {
        let page = self
            .subscribers(list_uuid, &ListOptions::default().filter("email", email))
            .await?;
        Ok(page.data.into_iter().next())
    }

    /// Fetches a subscriber by UUID.
    /// Returns configuration, transport, HTTP, or JSON decoding errors.
    pub async fn subscriber(&self, uuid: &str) -> Result<Subscriber, Error> {
        let resource: Resource<Subscriber> = self
            .transport
            .json(
                Method::GET,
                self.transport.url(&["subscribers", uuid])?,
                None::<&()>,
            )
            .await?;
        Ok(resource.data)
    }

    /// Creates a subscriber. Double opt-in behavior remains the server default unless overridden.
    /// Returns configuration, transport, HTTP (including validation), or decoding errors.
    pub async fn create_subscriber(
        &self,
        list_uuid: &str,
        attributes: &CreateSubscriber,
    ) -> Result<Subscriber, Error> {
        let resource: Resource<Subscriber> = self
            .transport
            .json(
                Method::POST,
                self.transport
                    .url(&["email-lists", list_uuid, "subscribers"])?,
                Some(attributes),
            )
            .await?;
        Ok(resource.data)
    }

    /// Fetches the server's next link, preserving its filters and ordering.
    ///
    /// `None` means there is no next link. Links outside the configured origin or
    /// API path are rejected before sending credentials. Other failures propagate.
    pub async fn next_page<T: DeserializeOwned>(
        &self,
        page: &Page<T>,
    ) -> Result<Option<Page<T>>, Error> {
        let Some(link) = &page.links.next else {
            return Ok(None);
        };
        let url = self.transport.pagination_url(link)?;
        self.transport
            .json(Method::GET, url, None::<&()>)
            .await
            .map(Some)
    }

    /// Unsubscribes an existing subscriber. HTTP and transport failures propagate.
    pub async fn unsubscribe_subscriber(&self, uuid: &str) -> Result<(), Error> {
        self.transport
            .empty(
                Method::POST,
                self.transport.url(&["subscribers", uuid, "unsubscribe"])?,
                None::<&()>,
            )
            .await
    }

    /// Resubscribes an existing subscriber. HTTP and transport failures propagate.
    pub async fn resubscribe_subscriber(&self, uuid: &str) -> Result<(), Error> {
        self.transport
            .empty(
                Method::POST,
                self.transport.url(&["subscribers", uuid, "resubscribe"])?,
                None::<&()>,
            )
            .await
    }

    /// Adds tags without replacing existing ones. HTTP and transport failures propagate.
    pub async fn add_subscriber_tags(&self, uuid: &str, tags: &[&str]) -> Result<(), Error> {
        self.transport
            .empty(
                Method::POST,
                self.transport.url(&["subscribers", uuid, "tags"])?,
                Some(&serde_json::json!({"tags": tags})),
            )
            .await
    }

    /// Removes only the supplied tags. HTTP and transport failures propagate.
    pub async fn remove_subscriber_tags(&self, uuid: &str, tags: &[&str]) -> Result<(), Error> {
        self.transport
            .empty(
                Method::DELETE,
                self.transport.url(&["subscribers", uuid, "tags"])?,
                Some(&serde_json::json!({"tags": tags})),
            )
            .await
    }
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
