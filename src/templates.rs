use crate::{Error, ListOptions, Mailcoach, Page, Template};
use reqwest::Method;
use serde::Serialize;

impl Mailcoach {
    /// Lists templates.
    pub async fn templates(&self, options: &ListOptions) -> Result<Page<Template>, Error> {
        self.list(&["templates"], options).await
    }
    /// Fetches a template.
    pub async fn template(&self, uuid: &str) -> Result<Template, Error> {
        self.resource(Method::GET, &["templates", uuid], None::<&()>)
            .await
    }
    /// Creates a template.
    pub async fn create_template(&self, attributes: &impl Serialize) -> Result<Template, Error> {
        self.resource(Method::POST, &["templates"], Some(attributes))
            .await
    }
    /// Updates a template.
    pub async fn update_template(
        &self,
        uuid: &str,
        attributes: &impl Serialize,
    ) -> Result<Template, Error> {
        self.resource(Method::PUT, &["templates", uuid], Some(attributes))
            .await
    }
    /// Deletes a template.
    pub async fn delete_template(&self, uuid: &str) -> Result<(), Error> {
        self.action(Method::DELETE, &["templates", uuid], None::<&()>)
            .await
    }
}
