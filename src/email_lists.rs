use crate::{EmailList, Error, ListOptions, Mailcoach, Page, Tag};
use reqwest::Method;
use serde::Serialize;

impl Mailcoach {
    /// Lists audience lists.
    ///
    /// # Errors
    /// Returns an [`Error`] for a failed request, API rejection or invalid response JSON.
    pub async fn email_lists(&self, options: &ListOptions) -> Result<Page<EmailList>, Error> {
        self.list(&["email-lists"], options).await
    }
    /// Fetches an audience list.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request, API rejection or invalid response JSON.
    pub async fn email_list(&self, uuid: &str) -> Result<EmailList, Error> {
        self.resource(Method::GET, &["email-lists", uuid], None::<&()>)
            .await
    }
    /// Creates an audience list.
    ///
    /// # Errors
    /// Returns an [`Error`] for invalid attributes, a failed request, API rejection or invalid response JSON.
    pub async fn create_email_list(&self, attributes: &impl Serialize) -> Result<EmailList, Error> {
        self.resource(Method::POST, &["email-lists"], Some(attributes))
            .await
    }
    /// Updates an audience list.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID or attributes, failed request, API rejection or invalid response JSON.
    pub async fn update_email_list(
        &self,
        uuid: &str,
        attributes: &impl Serialize,
    ) -> Result<EmailList, Error> {
        self.resource(Method::PUT, &["email-lists", uuid], Some(attributes))
            .await
    }
    /// Deletes an audience list.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn delete_email_list(&self, uuid: &str) -> Result<(), Error> {
        self.action(Method::DELETE, &["email-lists", uuid], None::<&()>)
            .await
    }
    /// Adds a tag to an audience list.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid list UUID or attributes, failed request, API rejection or invalid response JSON.
    pub async fn add_tag_to_email_list(
        &self,
        list: &str,
        attributes: &impl Serialize,
    ) -> Result<Tag, Error> {
        self.resource(
            Method::POST,
            &["email-lists", list, "tags"],
            Some(attributes),
        )
        .await
    }
    /// Updates a tag on an audience list.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID or attributes, failed request, API rejection or invalid response JSON.
    pub async fn update_tag_on_email_list(
        &self,
        list: &str,
        tag: &str,
        attributes: &impl Serialize,
    ) -> Result<Tag, Error> {
        self.resource(
            Method::PUT,
            &["email-lists", list, "tags", tag],
            Some(attributes),
        )
        .await
    }
    /// Deletes a tag from an audience list.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid UUID, failed request or API rejection.
    pub async fn delete_tag_from_email_list(&self, list: &str, tag: &str) -> Result<(), Error> {
        self.action(
            Method::DELETE,
            &["email-lists", list, "tags", tag],
            None::<&()>,
        )
        .await
    }
    /// Unsubscribes an email address from an audience list without looking up its UUID.
    ///
    /// # Errors
    /// Returns an [`Error`] for an invalid list UUID, failed request or API rejection.
    pub async fn unsubscribe_email(&self, list: &str, email: &str) -> Result<(), Error> {
        self.action(
            Method::POST,
            &["email-lists", list, "unsubscribe"],
            Some(&serde_json::json!({"email": email})),
        )
        .await
    }
}
