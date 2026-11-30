use crate::{Error, ListOptions, Mailcoach, Page, TransactionalMail, TransactionalMailTemplate};
use reqwest::Method;
use serde::Serialize;

impl Mailcoach {
    /// Lists sent transactional mails.
    pub async fn transactional_mails(
        &self,
        options: &ListOptions,
    ) -> Result<Page<TransactionalMail>, Error> {
        self.list(&["transactional-mails"], options).await
    }
    /// Fetches a sent transactional mail.
    pub async fn transactional_mail(&self, uuid: &str) -> Result<TransactionalMail, Error> {
        self.resource(Method::GET, &["transactional-mails", uuid], None::<&()>)
            .await
    }
    /// Lists transactional templates.
    pub async fn transactional_mail_templates(
        &self,
        options: &ListOptions,
    ) -> Result<Page<TransactionalMailTemplate>, Error> {
        self.list(&["transactional-mails", "templates"], options)
            .await
    }
    /// Fetches a transactional template.
    pub async fn transactional_mail_template(
        &self,
        uuid: &str,
    ) -> Result<TransactionalMailTemplate, Error> {
        self.resource(
            Method::GET,
            &["transactional-mails", "templates", uuid],
            None::<&()>,
        )
        .await
    }
    /// Sends a named transactional template. Attributes include `mail_name`, sender,
    /// recipients, replacements, attachments, subject, cc, bcc, reply_to, fake and store.
    pub async fn send_transaction_mail(&self, attributes: &impl Serialize) -> Result<(), Error> {
        self.action(
            Method::POST,
            &["transactional-mails", "send"],
            Some(attributes),
        )
        .await
    }
}
