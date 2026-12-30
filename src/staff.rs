//! HTTP transport for calls to the Caduceus staff.

use crate::manifest::Result;
use reqwest::{redirect::Policy, Client, ClientBuilder, RequestBuilder, Url};
use std::{env, path::PathBuf, time::Duration};

/// The default Unix socket for same-host calls.
pub const DEFAULT_STAFF_SOCKET: &str = "/run/caduceus/staff.sock";
/// The HTTP origin used for requests sent over the Unix socket.
pub const DEFAULT_STAFF_ORIGIN: &str = "http://caduceus.local";

/// A reusable HTTP client with a configured staff origin and transport.
#[derive(Clone, Debug)]
pub struct StaffClient {
    client: Client,
    base: Url,
}

impl StaffClient {
    /// Connect directly to the specified Unix socket.
    pub fn from_socket(socket: impl Into<PathBuf>, timeout: Duration) -> Result<Self> {
        Ok(Self {
            client: Self::builder(timeout).unix_socket(socket.into()).build()?,
            base: Url::parse(DEFAULT_STAFF_ORIGIN)?,
        })
    }

    /// Use `CADUCEUS_STAFF_SOCKET` when non-empty, otherwise the default socket.
    pub fn local(timeout: Duration) -> Result<Self> {
        let socket = env::var_os("CADUCEUS_STAFF_SOCKET")
            .filter(|socket| !socket.is_empty())
            .map_or_else(|| PathBuf::from(DEFAULT_STAFF_SOCKET), PathBuf::from);
        Self::from_socket(socket, timeout)
    }

    /// Connect directly to an explicit HTTP(S) origin. Any base path is discarded.
    pub fn from_url(base: &str, timeout: Duration) -> Result<Self> {
        let base = Url::parse(base)?;
        if !matches!(base.scheme(), "http" | "https")
            || base.host_str().is_none_or(str::is_empty)
            || !base.username().is_empty()
            || base.password().is_some()
            || base.query().is_some()
            || base.fragment().is_some()
        {
            return Err(
                "staff base must be an HTTP(S) origin without credentials, query or fragment".into(),
            );
        }
        Ok(Self {
            client: Self::builder(timeout).build()?,
            base: base.join("/")?,
        })
    }

    /// Use a non-empty origin from `url_env`, otherwise use the local socket.
    pub fn from_env_or_local(url_env: &str, timeout: Duration) -> Result<Self> {
        match env::var(url_env) {
            Ok(base) if !base.is_empty() => Self::from_url(&base, timeout),
            Ok(_) | Err(env::VarError::NotPresent) => Self::local(timeout),
            Err(error) => Err(error.into()),
        }
    }

    /// Borrow the underlying client for custom requests.
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Borrow the configured origin URL.
    pub fn base(&self) -> &Url {
        &self.base
    }

    /// Resolve a request path without changing the configured origin.
    pub fn url(&self, path: &str) -> Result<Url> {
        let url = self.base.join(path)?;
        if url.origin() != self.base.origin()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err(
                "staff request path must stay on the configured origin without credentials".into(),
            );
        }
        Ok(url)
    }

    /// Build a GET request to a staff path.
    pub fn get(&self, path: &str) -> Result<RequestBuilder> {
        Ok(self.client.get(self.url(path)?))
    }

    /// Build a POST request to a staff path.
    pub fn post(&self, path: &str) -> Result<RequestBuilder> {
        Ok(self.client.post(self.url(path)?))
    }

    fn builder(timeout: Duration) -> ClientBuilder {
        Client::builder()
            .timeout(timeout)
            .redirect(Policy::none())
            .no_proxy()
    }
}
