use std::{fmt, time::Duration};

use reqwest::{Client, Method, header};
use serde::{Serialize, de::DeserializeOwned};
use url::Url;

use crate::{ApiError, ConfigError, Error};

#[derive(Clone)]
pub(crate) struct Transport {
    client: Client,
    base: Url,
}

impl fmt::Debug for Transport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Transport")
            .field("base", &self.base)
            .finish_non_exhaustive()
    }
}

impl Transport {
    pub fn new(api_token: &str, endpoint: &str, timeout: Duration) -> Result<Self, Error> {
        if timeout.is_zero() {
            return Err(ConfigError::InvalidTimeout.into());
        }
        let mut base = Url::parse(endpoint).map_err(|_| ConfigError::InvalidEndpoint)?;
        if !matches!(base.scheme(), "http" | "https")
            || base.host_str().is_none()
            || !base.username().is_empty()
            || base.password().is_some()
            || base.query().is_some()
            || base.fragment().is_some()
        {
            return Err(ConfigError::InvalidEndpoint.into());
        }
        let path = base.path().trim_end_matches('/');
        let path = if path.ends_with("/api") {
            format!("{path}/")
        } else {
            format!("{path}/api/")
        };
        base.set_path(&path);

        if api_token.trim().is_empty() {
            return Err(ConfigError::MissingToken.into());
        }
        let mut token = header::HeaderValue::from_str(&format!("Bearer {api_token}"))
            .map_err(|_| ConfigError::InvalidToken)?;
        token.set_sensitive(true);
        let mut headers = header::HeaderMap::new();
        headers.insert(header::AUTHORIZATION, token);
        headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/json"),
        );
        let client = Client::builder()
            .default_headers(headers)
            .user_agent(concat!(
                env!("CARGO_PKG_NAME"),
                "/",
                env!("CARGO_PKG_VERSION")
            ))
            .timeout(timeout)
            // A redirect must not change a write's meaning or forward credentials.
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()?;
        Ok(Self { client, base })
    }

    pub fn endpoint(&self) -> &str {
        self.base.as_str()
    }

    pub fn url(&self, segments: &[&str]) -> Result<Url, Error> {
        if segments
            .iter()
            .any(|part| part.trim().is_empty() || matches!(*part, "." | ".."))
        {
            return Err(Error::InvalidIdentifier);
        }
        let mut url = self.base.clone();
        url.path_segments_mut()
            .map_err(|()| ConfigError::InvalidEndpoint)?
            .pop_if_empty()
            .extend(segments);
        Ok(url)
    }

    pub fn pagination_url(&self, link: &str) -> Result<Url, Error> {
        let url = self.base.join(link).map_err(|_| Error::InvalidApiUrl)?;
        if url.origin() != self.base.origin()
            || !url.path().starts_with(self.base.path())
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
        {
            return Err(Error::InvalidApiUrl);
        }
        Ok(url)
    }

    pub async fn json<T: DeserializeOwned>(
        &self,
        method: Method,
        url: Url,
        body: Option<&impl Serialize>,
    ) -> Result<T, Error> {
        let bytes = self.request(method, url, body).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    pub async fn empty(
        &self,
        method: Method,
        url: Url,
        body: Option<&impl Serialize>,
    ) -> Result<(), Error> {
        self.request(method, url, body).await?;
        Ok(())
    }

    pub(crate) async fn request(
        &self,
        method: Method,
        url: Url,
        body: Option<&impl Serialize>,
    ) -> Result<Vec<u8>, Error> {
        let mut request = self.client.request(method, url);
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request.send().await?;
        let status = response.status();
        let retry_after = response
            .headers()
            .get(header::RETRY_AFTER)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let bytes = response.bytes().await?.to_vec();
        if !status.is_success() {
            return Err(
                Box::new(ApiError::from_response(status.as_u16(), retry_after, bytes)).into(),
            );
        }
        Ok(bytes)
    }
}
