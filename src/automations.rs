use crate::{AutomationMail, Error, ListOptions, Mailcoach, Page};
use reqwest::Method;
use serde::Serialize;

impl Mailcoach {
    /// Triggers an automation for the supplied subscriber UUIDs.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid automation UUID, failed request or API rejection.
    pub async fn trigger_automation(&self, uuid: &str, subscribers: &[&str]) -> Result<(), Error> {
        self.action(
            Method::POST,
            &["automations", uuid, "trigger"],
            Some(&serde_json::json!({"subscribers": subscribers})),
        )
        .await
    }
    /// Lists automation mails.
    ///
    /// # Errors
    /// Returns an [`Error`] for a failed request, API rejection or invalid response JSON.
    pub async fn automation_mails(
        &self,
        options: &ListOptions,
    ) -> Result<Page<AutomationMail>, Error> {
        self.list(&["automation-mails"], options).await
    }
    /// Fetches an automation mail.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request, API rejection or invalid response JSON.
    pub async fn automation_mail(&self, uuid: &str) -> Result<AutomationMail, Error> {
        self.resource(Method::GET, &["automation-mails", uuid], None::<&()>)
            .await
    }
    /// Creates an automation mail.
    ///
    /// # Errors
    /// Returns an [`Error`] for invalid attributes, a failed request, API rejection or invalid response JSON.
    pub async fn create_automation_mail(
        &self,
        attributes: &impl Serialize,
    ) -> Result<AutomationMail, Error> {
        self.resource(Method::POST, &["automation-mails"], Some(attributes))
            .await
    }
    /// Updates an automation mail.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID or attributes, failed request, API rejection or invalid response JSON.
    pub async fn update_automation_mail(
        &self,
        uuid: &str,
        attributes: &impl Serialize,
    ) -> Result<AutomationMail, Error> {
        self.resource(Method::PUT, &["automation-mails", uuid], Some(attributes))
            .await
    }
    /// Deletes an automation mail.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn delete_automation_mail(&self, uuid: &str) -> Result<(), Error> {
        self.action(Method::DELETE, &["automation-mails", uuid], None::<&()>)
            .await
    }
}
