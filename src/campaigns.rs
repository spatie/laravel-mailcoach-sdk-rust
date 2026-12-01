use crate::{
    Campaign, CampaignBounce, CampaignClick, CampaignOpen, CampaignUnsubscribe, Error, ListOptions,
    Mailcoach, Page,
};
use reqwest::Method;
use serde::Serialize;

impl Mailcoach {
    /// Lists campaigns with optional filters and ordering.
    ///
    /// # Errors
    /// Returns an [`Error`] for a failed request, API rejection or invalid response JSON.
    pub async fn campaigns(&self, options: &ListOptions) -> Result<Page<Campaign>, Error> {
        self.list(&["campaigns"], options).await
    }
    /// Fetches a campaign including available web-view HTML.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request, API rejection or invalid response JSON.
    pub async fn campaign(&self, uuid: &str) -> Result<Campaign, Error> {
        self.resource(Method::GET, &["campaigns", uuid], None::<&()>)
            .await
    }
    /// Creates a draft without sending or scheduling it. Accepts any serializable attributes.
    ///
    /// # Errors
    /// Returns an [`Error`] for invalid attributes, a failed request, API rejection or invalid response JSON.
    pub async fn create_campaign(&self, attributes: &impl Serialize) -> Result<Campaign, Error> {
        self.resource(Method::POST, &["campaigns"], Some(attributes))
            .await
    }
    /// Updates campaign attributes.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID or attributes, failed request, API rejection or invalid response JSON.
    pub async fn update_campaign(
        &self,
        uuid: &str,
        attributes: &impl Serialize,
    ) -> Result<Campaign, Error> {
        self.resource(Method::PUT, &["campaigns", uuid], Some(attributes))
            .await
    }
    /// Deletes a campaign.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn delete_campaign(&self, uuid: &str) -> Result<(), Error> {
        self.action(Method::DELETE, &["campaigns", uuid], None::<&()>)
            .await
    }
    /// Sends a test to one or more addresses, comma-separated as required by Mailcoach.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn send_test(&self, uuid: &str, emails: &[&str]) -> Result<(), Error> {
        self.action(
            Method::POST,
            &["campaigns", uuid, "send-test"],
            Some(&serde_json::json!({"email": emails.join(",")})),
        )
        .await
    }
    /// Sends a campaign. This is an explicit, potentially irreversible operation.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn send(&self, uuid: &str) -> Result<(), Error> {
        self.action(Method::POST, &["campaigns", uuid, "send"], None::<&()>)
            .await
    }
    /// Lists campaign opens.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request, API rejection or invalid response JSON.
    pub async fn campaign_opens(
        &self,
        uuid: &str,
        options: &ListOptions,
    ) -> Result<Page<CampaignOpen>, Error> {
        self.list(&["campaigns", uuid, "opens"], options).await
    }
    /// Lists campaign clicks.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request, API rejection or invalid response JSON.
    pub async fn campaign_clicks(
        &self,
        uuid: &str,
        options: &ListOptions,
    ) -> Result<Page<CampaignClick>, Error> {
        self.list(&["campaigns", uuid, "clicks"], options).await
    }
    /// Lists campaign bounces.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request, API rejection or invalid response JSON.
    pub async fn campaign_bounces(
        &self,
        uuid: &str,
        options: &ListOptions,
    ) -> Result<Page<CampaignBounce>, Error> {
        self.list(&["campaigns", uuid, "bounces"], options).await
    }
    /// Lists campaign unsubscribes.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request, API rejection or invalid response JSON.
    pub async fn campaign_unsubscribes(
        &self,
        uuid: &str,
        options: &ListOptions,
    ) -> Result<Page<CampaignUnsubscribe>, Error> {
        self.list(&["campaigns", uuid, "unsubscribes"], options)
            .await
    }
}
