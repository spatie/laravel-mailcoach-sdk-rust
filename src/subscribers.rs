use crate::{Error, ListOptions, Mailcoach, Page, Subscriber};
use reqwest::Method;
use serde::Serialize;

impl Mailcoach {
    /// Lists subscribers in an audience list.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid list UUID, failed request, API rejection or invalid response JSON.
    pub async fn subscribers(
        &self,
        list: &str,
        options: &ListOptions,
    ) -> Result<Page<Subscriber>, Error> {
        self.list(&["email-lists", list, "subscribers"], options)
            .await
    }
    /// Finds an email without changing subscription state. Only an empty successful page returns None.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid list UUID, failed request, API rejection or invalid response JSON.
    pub async fn find_by_email(
        &self,
        list: &str,
        email: &str,
    ) -> Result<Option<Subscriber>, Error> {
        Ok(self
            .subscribers(list, &ListOptions::default().filter("email", email))
            .await?
            .data
            .into_iter()
            .next())
    }
    /// Fetches a subscriber.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request, API rejection or invalid response JSON.
    pub async fn subscriber(&self, uuid: &str) -> Result<Subscriber, Error> {
        self.resource(Method::GET, &["subscribers", uuid], None::<&()>)
            .await
    }
    /// Creates a subscriber. Confirmation remains the server default unless explicitly overridden.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid list UUID or attributes, failed request, API rejection or invalid response JSON.
    pub async fn create_subscriber(
        &self,
        list: &str,
        attributes: &impl Serialize,
    ) -> Result<Subscriber, Error> {
        self.resource(
            Method::POST,
            &["email-lists", list, "subscribers"],
            Some(attributes),
        )
        .await
    }
    /// Partially updates subscriber attributes.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID or attributes, failed request, API rejection or invalid response JSON.
    pub async fn update_subscriber(
        &self,
        uuid: &str,
        attributes: &impl Serialize,
    ) -> Result<Subscriber, Error> {
        self.resource(Method::PATCH, &["subscribers", uuid], Some(attributes))
            .await
    }
    /// Deletes a subscriber.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn delete_subscriber(&self, uuid: &str) -> Result<(), Error> {
        self.action(Method::DELETE, &["subscribers", uuid], None::<&()>)
            .await
    }
    /// Confirms a subscriber.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn confirm_subscriber(&self, uuid: &str) -> Result<(), Error> {
        self.action(Method::POST, &["subscribers", uuid, "confirm"], None::<&()>)
            .await
    }
    /// Resends a confirmation message.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn resend_confirmation(&self, uuid: &str) -> Result<(), Error> {
        self.action(
            Method::POST,
            &["subscribers", uuid, "resend-confirmation"],
            None::<&()>,
        )
        .await
    }
    /// Unsubscribes a subscriber.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn unsubscribe_subscriber(&self, uuid: &str) -> Result<(), Error> {
        self.action(
            Method::POST,
            &["subscribers", uuid, "unsubscribe"],
            None::<&()>,
        )
        .await
    }
    /// Resubscribes a subscriber.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn resubscribe_subscriber(&self, uuid: &str) -> Result<(), Error> {
        self.action(
            Method::POST,
            &["subscribers", uuid, "resubscribe"],
            None::<&()>,
        )
        .await
    }
    /// Adds tags without replacing existing tags.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn add_subscriber_tags(&self, uuid: &str, tags: &[&str]) -> Result<(), Error> {
        self.action(
            Method::POST,
            &["subscribers", uuid, "tags"],
            Some(&serde_json::json!({"tags": tags})),
        )
        .await
    }
    /// Removes only the supplied tags.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn remove_subscriber_tags(&self, uuid: &str, tags: &[&str]) -> Result<(), Error> {
        self.action(
            Method::DELETE,
            &["subscribers", uuid, "tags"],
            Some(&serde_json::json!({"tags": tags})),
        )
        .await
    }
}
