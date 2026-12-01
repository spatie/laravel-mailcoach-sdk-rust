//! Request values, API resources, and pagination envelopes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

mod resources;
pub use resources::*;

/// A Mailcoach campaign. Unmodeled server fields remain available in `extra`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Campaign {
    /// Campaign UUID.
    pub uuid: String,
    /// Campaign name.
    pub name: String,
    /// Server status, including future statuses unknown to this SDK.
    pub status: String,
    /// Audience list UUID, absent when no list is assigned.
    pub email_list_uuid: Option<String>,
    /// Creation timestamp as returned by the installation.
    pub created_at: Option<String>,
    /// Sending timestamp; `None` for an unsent campaign.
    pub sent_at: Option<String>,
    /// Public web-view HTML, populated on the details endpoint.
    pub webview_html: Option<String>,
    /// Source HTML.
    pub html: Option<String>,
    /// Final email HTML.
    pub email_html: Option<String>,
    /// Additional fields returned by the server.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Subscriber record, including confirmation and unsubscribe state.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Subscriber {
    /// Subscriber UUID.
    pub uuid: String,
    /// Audience list UUID.
    pub email_list_uuid: String,
    /// Email address.
    pub email: String,
    /// Given name.
    pub first_name: Option<String>,
    /// Family name.
    pub last_name: Option<String>,
    /// Confirmation timestamp.
    pub subscribed_at: Option<String>,
    /// Unsubscribe timestamp.
    pub unsubscribed_at: Option<String>,
    /// Subscriber tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Additional fields returned by the server.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Subscriber {
    /// Whether the subscriber is confirmed and has not unsubscribed.
    #[must_use]
    pub fn is_subscribed(&self) -> bool {
        self.subscribed_at.is_some() && self.unsubscribed_at.is_none()
    }

    /// Whether neither confirmation nor unsubscription has occurred.
    #[must_use]
    pub fn is_unconfirmed(&self) -> bool {
        self.subscribed_at.is_none() && self.unsubscribed_at.is_none()
    }
}

/// Attributes for creating a subscriber. Confirmation is not skipped by default.
#[derive(Debug, Clone, Serialize, Default)]
pub struct CreateSubscriber {
    /// Subscriber email address, validated by the server.
    pub email: String,
    /// Given name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Family name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Tags to apply.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Custom subscriber data.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub extra_attributes: BTreeMap<String, Value>,
    /// Explicitly bypass double opt-in. Omitted unless selected by the caller.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_confirmation: Option<bool>,
    /// Reject creation when the email already exists in the list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
}

impl CreateSubscriber {
    /// Creates a request containing only an email address.
    #[must_use]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            ..Self::default()
        }
    }
}

/// Attributes for a new draft. Creating one never sends or schedules it.
#[derive(Debug, Clone, Serialize, Default)]
pub struct CreateCampaign {
    /// Internal campaign name.
    pub name: String,
    /// Audience list UUID.
    pub email_list_uuid: String,
    /// Email subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Sender email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_email: Option<String>,
    /// Sender display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_name: Option<String>,
    /// Template UUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_uuid: Option<String>,
    /// Template fields; Markdown editor fields accept string values.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, Value>,
    /// HTML when not using template fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
}

impl CreateCampaign {
    /// Creates a draft request with a name and audience list.
    #[must_use]
    pub fn new(name: impl Into<String>, email_list_uuid: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            email_list_uuid: email_list_uuid.into(),
            ..Self::default()
        }
    }
}

/// Query parameters shared by paginated resource endpoints.
#[derive(Debug, Clone, Default)]
pub struct ListOptions {
    /// One-based page number; `None` uses the server default.
    pub page: Option<u64>,
    /// Requested page size, subject to server limits.
    pub per_page: Option<u64>,
    /// Server sort expression, for example `-sent`.
    pub sort: Option<String>,
    /// Server filter names without the `filter[...]` wrapper.
    pub filters: BTreeMap<String, String>,
}

impl ListOptions {
    /// Select a one-based page number. Mailcoach validates the requested page.
    #[must_use]
    pub fn page(mut self, page: u64) -> Self {
        self.page = Some(page);
        self
    }

    /// Request a page size, subject to the installation's limits.
    #[must_use]
    pub fn per_page(mut self, per_page: u64) -> Self {
        self.per_page = Some(per_page);
        self
    }

    /// Order by a server sort expression, for example `-sent`.
    #[must_use]
    pub fn sort(mut self, sort: impl Into<String>) -> Self {
        self.sort = Some(sort.into());
        self
    }

    /// Adds a server-side filter, encoding its value exactly once.
    #[must_use]
    pub fn filter(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.filters.insert(name.into(), value.into());
        self
    }

    pub(crate) fn append_query(&self, url: &mut url::Url) {
        let mut query = url.query_pairs_mut();
        if let Some(page) = self.page {
            query.append_pair("page", &page.to_string());
        }
        if let Some(per_page) = self.per_page {
            query.append_pair("per_page", &per_page.to_string());
        }
        if let Some(sort) = &self.sort {
            query.append_pair("sort", sort);
        }
        for (key, value) in &self.filters {
            query.append_pair(&format!("filter[{key}]"), value);
        }
    }
}

/// One page of resources. Fetch the next page with `Mailcoach::next_page`.
#[derive(Debug, Clone, Deserialize)]
pub struct Page<T> {
    /// Records in this page.
    pub data: Vec<T>,
    /// Server pagination links.
    pub links: PaginationLinks,
    /// Counts and current page information.
    pub meta: PaginationMeta,
}

/// Server-provided navigation links.
#[derive(Debug, Clone, Deserialize)]
pub struct PaginationLinks {
    /// First page URL.
    pub first: Option<String>,
    /// Last page URL.
    pub last: Option<String>,
    /// Previous page URL.
    pub prev: Option<String>,
    /// Next page URL; `None` marks the end of the collection.
    pub next: Option<String>,
}

/// Pagination counts returned by Mailcoach.
#[derive(Debug, Clone, Deserialize)]
pub struct PaginationMeta {
    /// One-based current page.
    pub current_page: u64,
    /// Total number of matching resources.
    pub total: u64,
    /// Number of resources per page, when supplied.
    pub per_page: Option<u64>,
    /// Last page number, when supplied.
    pub last_page: Option<u64>,
}

#[derive(Deserialize)]
pub(crate) struct Resource<T> {
    pub data: T,
}
