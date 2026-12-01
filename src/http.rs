use serde::Serialize;
use serde_json::Value;

use crate::{Error, Mailcoach, Method};

impl Mailcoach {
    /// Requests a custom endpoint under this API base. Absolute links must stay
    /// within the configured API origin and path, including for writes.
    /// JSON is returned as a value; empty or non-JSON success bodies as strings.
    ///
    /// # Errors
    /// Returns an [`Error`] for an unsafe URI, invalid payload, failed request or API rejection.
    pub async fn request(
        &self,
        method: Method,
        uri: &str,
        payload: Option<&impl Serialize>,
    ) -> Result<Value, Error> {
        let bytes = self
            .transport
            .request(method, self.transport.pagination_url(uri)?, payload)
            .await?;
        Ok(serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned())))
    }

    /// Gets a custom API endpoint, retaining the same HTTP errors as typed methods.
    ///
    /// # Errors
    /// Returns an [`Error`] for an unsafe URI, failed request or API rejection.
    pub async fn get(&self, uri: &str) -> Result<Value, Error> {
        self.request(Method::GET, uri, None::<&()>).await
    }

    /// Posts serializable attributes to a custom API endpoint.
    ///
    /// # Errors
    /// Returns an [`Error`] for an unsafe URI, invalid payload, failed request or API rejection.
    pub async fn post(&self, uri: &str, payload: &impl Serialize) -> Result<Value, Error> {
        self.request(Method::POST, uri, Some(payload)).await
    }

    /// Replaces attributes at a custom API endpoint.
    ///
    /// # Errors
    /// Returns an [`Error`] for an unsafe URI, invalid payload, failed request or API rejection.
    pub async fn put(&self, uri: &str, payload: &impl Serialize) -> Result<Value, Error> {
        self.request(Method::PUT, uri, Some(payload)).await
    }

    /// Patches attributes at a custom API endpoint.
    ///
    /// # Errors
    /// Returns an [`Error`] for an unsafe URI, invalid payload, failed request or API rejection.
    pub async fn patch(&self, uri: &str, payload: &impl Serialize) -> Result<Value, Error> {
        self.request(Method::PATCH, uri, Some(payload)).await
    }

    /// Deletes at a custom API endpoint, optionally including attributes.
    ///
    /// # Errors
    /// Returns an [`Error`] for an unsafe URI, invalid payload, failed request or API rejection.
    pub async fn delete(
        &self,
        uri: &str,
        payload: Option<&impl Serialize>,
    ) -> Result<Value, Error> {
        self.request(Method::DELETE, uri, payload).await
    }
}
