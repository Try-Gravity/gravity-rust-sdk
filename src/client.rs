use crate::error::Error;
use crate::messages::last_conversational_messages;
use crate::types::{Ad, AdRequest};
use serde::Deserialize;
use serde_json::{json, Value};

/// Production Gravity ad endpoint used by the other publisher SDKs.
pub const DEFAULT_API_URL: &str = "https://server.trygravity.ai/api/v1/ad";
#[cfg(not(target_arch = "wasm32"))]
const DEFAULT_TIMEOUT_SECS: u64 = 4;
const DEFAULT_RELEVANCY: f64 = 0.2;
const SDK_NAME: &str = "gravity-ads";

#[derive(Deserialize)]
#[serde(untagged)]
enum Response {
    Many(Vec<Ad>),
    One(Box<Ad>),
    Envelope { ads: Vec<Ad> },
}

/// Reuse one client across calls.
///
/// Native clients request test ads until [`Gravity::production`] is called.
/// Browser WASM and untrusted desktop apps should use [`Gravity::via_proxy`].
#[derive(Clone)]
pub struct Gravity {
    http: reqwest::Client,
    endpoint: String,
    key: Option<String>,
    live: bool,
    relevancy: f64,
    supports_spec: bool,
    supports_frames: bool,
}

impl Gravity {
    fn build_http() -> Result<reqwest::Client, Error> {
        let builder = reqwest::Client::builder();
        #[cfg(not(target_arch = "wasm32"))]
        let builder = builder
            .timeout(std::time::Duration::from_secs(DEFAULT_TIMEOUT_SECS))
            .redirect(reqwest::redirect::Policy::none());
        Ok(builder.build()?)
    }

    fn with_endpoint(endpoint: impl Into<String>, key: Option<String>) -> Result<Self, Error> {
        Ok(Self {
            http: Self::build_http()?,
            endpoint: endpoint.into(),
            key,
            live: false,
            relevancy: DEFAULT_RELEVANCY,
            supports_spec: false,
            supports_frames: false,
        })
    }

    /// Server or trusted native process. Never distribute a publisher key in a
    /// client binary, WASM bundle, or desktop app.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(key: &str) -> Result<Self, Error> {
        let key = key.trim();
        if key.is_empty() {
            return Err(Error::MissingApiKey);
        }
        Self::with_endpoint(DEFAULT_API_URL, Some(key.to_string()))
    }

    /// Read `GRAVITY_API_KEY` from the environment.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_env() -> Result<Self, Error> {
        let key = std::env::var("GRAVITY_API_KEY").unwrap_or_default();
        Self::new(&key)
    }

    /// Call a publisher backend that holds the API key.
    ///
    /// Use this from WASM and from desktop apps. `endpoint` is the absolute URL
    /// of your own authenticated route.
    pub fn via_proxy(endpoint: &str) -> Result<Self, Error> {
        Self::with_endpoint(endpoint, None)
    }

    /// Switch to real ads. The default is test ads.
    pub fn production(mut self) -> Self {
        self.live = true;
        self
    }

    /// Override the ad endpoint. Tests point this at a local mock.
    pub fn endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into();
        self
    }

    /// Minimum relevancy threshold, 0.0–1.0. Default `0.2`.
    pub fn relevancy(mut self, relevancy: f64) -> Self {
        self.relevancy = relevancy.clamp(0.0, 1.0);
        self
    }

    /// Declare that the downstream renderer can paint a `renderer_spec`.
    /// Custom markup should leave this off, which is the default.
    pub fn supports_spec(mut self, enabled: bool) -> Self {
        self.supports_spec = enabled;
        self
    }

    /// Declare that the downstream renderer can host iframe creatives.
    pub fn supports_frames(mut self, enabled: bool) -> Self {
        self.supports_frames = enabled;
        self
    }

    fn payload(&self, mut request: AdRequest) -> Value {
        request.messages = last_conversational_messages(&request.messages, 2);
        if request.user.id.is_none() {
            request.user.id = request
                .user
                .user_id
                .clone()
                .or_else(|| Some("anonymous".into()));
        }
        let mut body = serde_json::to_value(&request).unwrap_or_else(|_| json!({}));
        body["sdk"] = json!({"name": SDK_NAME, "version": env!("CARGO_PKG_VERSION")});
        body["testAd"] = json!(!self.live);
        body["relevancy"] = json!(self.relevancy);
        body["supportsSpec"] = json!(self.supports_spec);
        body["supportsFrames"] = json!(self.supports_frames);
        if self.live {
            if let Some(obj) = body.as_object_mut() {
                obj.remove("alwaysReturn");
                obj.remove("adLayout");
                obj.remove("testAdFormat");
            }
        }
        if request.consent.is_none() {
            if let Some(obj) = body.as_object_mut() {
                obj.remove("consent");
            }
        }
        body
    }

    async fn send(&self, request: AdRequest) -> Result<Vec<Ad>, Error> {
        let mut post = self.http.post(&self.endpoint).json(&self.payload(request));
        if let Some(key) = &self.key {
            post = post.bearer_auth(key);
        }
        let response = post.send().await?;
        let status = response.status();
        if matches!(status.as_u16(), 202 | 204) {
            return Ok(Vec::new());
        }
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(Error::Status {
                status: status.as_u16(),
                body,
            });
        }
        let value: Value = response
            .json()
            .await
            .map_err(|err| Error::Decode(err.to_string()))?;
        decode_ads(value)
    }

    /// Returns an empty list on no fill (HTTP 202/204). Other HTTP and decode
    /// errors are returned.
    pub async fn get_ads(&self, request: AdRequest) -> Result<Vec<Ad>, Error> {
        self.send(request).await
    }
}

fn decode_ads(value: Value) -> Result<Vec<Ad>, Error> {
    match serde_json::from_value::<Response>(value) {
        Ok(Response::Many(ads)) => Ok(ads),
        Ok(Response::One(ad)) => Ok(vec![*ad]),
        Ok(Response::Envelope { ads }) => Ok(ads),
        Err(err) => Err(Error::Decode(err.to_string())),
    }
}

/// Blocking client for desktop apps and other runtimes without Tokio.
#[cfg(all(feature = "blocking", not(target_arch = "wasm32")))]
#[derive(Clone)]
pub struct BlockingGravity {
    http: reqwest::blocking::Client,
    inner: Gravity,
}

#[cfg(all(feature = "blocking", not(target_arch = "wasm32")))]
impl BlockingGravity {
    fn wrap(inner: Gravity) -> Result<Self, Error> {
        let http = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(DEFAULT_TIMEOUT_SECS))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self { http, inner })
    }

    /// Server or trusted native process. See [`Gravity::new`].
    pub fn new(key: &str) -> Result<Self, Error> {
        Self::wrap(Gravity::new(key)?)
    }

    /// Read `GRAVITY_API_KEY` from the environment.
    pub fn from_env() -> Result<Self, Error> {
        Self::wrap(Gravity::from_env()?)
    }

    /// Call a publisher backend that holds the API key.
    pub fn via_proxy(endpoint: &str) -> Result<Self, Error> {
        Self::wrap(Gravity::via_proxy(endpoint)?)
    }

    /// Switch to real ads. The default is test ads.
    pub fn production(mut self) -> Self {
        self.inner = self.inner.production();
        self
    }

    /// Override the ad endpoint.
    pub fn endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.inner = self.inner.endpoint(endpoint);
        self
    }

    /// Returns an empty list on no fill (HTTP 202/204).
    pub fn get_ads(&self, request: AdRequest) -> Result<Vec<Ad>, Error> {
        let mut post = self
            .http
            .post(&self.inner.endpoint)
            .json(&self.inner.payload(request));
        if let Some(key) = &self.inner.key {
            post = post.bearer_auth(key);
        }
        let response = post.send()?;
        let status = response.status();
        if matches!(status.as_u16(), 202 | 204) {
            return Ok(Vec::new());
        }
        if !status.is_success() {
            let body = response.text().unwrap_or_default();
            return Err(Error::Status {
                status: status.as_u16(),
                body,
            });
        }
        let value: Value = response
            .json()
            .map_err(|err| Error::Decode(err.to_string()))?;
        decode_ads(value)
    }
}
