//! The asynchronous [`Client`] and the low-level request layer.
//!
//! This mirrors `robin_stocks/robinhood/globals.py` + the request helpers in
//! `helper.py`, but instead of a process-global `requests.Session` the state is
//! held inside a [`Client`] value (no global mutable state).

use std::sync::Arc;
use std::time::{Duration, Instant};

use reqwest::header::{self, HeaderMap, HeaderName, HeaderValue};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::sync::{Mutex, RwLock};

use crate::error::{Error, Result};

/// The Robinhood API version header sent on every request (matches the web app).
const ROBINHOOD_API_VERSION: &str = "1.431.4";

// Defaults chosen so requests are indistinguishable from the Robinhood web
// client (which makes `fetch`/XHR calls from `https://robinhood.com`). Robinhood
// has been known to flag/email accounts whose traffic looks automated, so the
// client identifies itself as a recent Chrome on Windows by default. All of
// these are overridable through [`ClientBuilder`].
const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/148.0.0.0 Safari/537.36";
const DEFAULT_SEC_CH_UA: &str =
    "\"Chromium\";v=\"148\", \"Google Chrome\";v=\"148\", \"Not/A)Brand\";v=\"99\"";
const DEFAULT_SEC_CH_UA_PLATFORM: &str = "\"Windows\"";
const DEFAULT_ACCEPT_LANGUAGE: &str = "en-US,en;q=0.9";
const DEFAULT_TIMEZONE: &str = "America/New_York";
const ROBINHOOD_ORIGIN: &str = "https://robinhood.com";
const ROBINHOOD_REFERER: &str = "https://robinhood.com/";

/// Status codes that `request_post` tolerates without erroring; the JSON body is
/// returned so the caller can inspect error details (used by login / orders).
const PERMISSIVE_STATUSES: &[u16] = &[
    200, 201, 202, 204, 301, 302, 303, 304, 307, 400, 401, 402, 403,
];

/// Mutable per-session state shared behind an `Arc<RwLock<..>>`.
#[derive(Debug, Default)]
pub(crate) struct SessionState {
    pub logged_in: bool,
    /// Full `Authorization` header value, e.g. `"Bearer abc123"`.
    pub authorization: Option<String>,
    /// The device token negotiated/loaded at login time.
    pub device_token: Option<String>,
}

/// An asynchronous Robinhood API client.
///
/// Clones are cheap and share the same underlying HTTP connection pool and
/// session state, so a logged-in `Client` can be cloned across tasks.
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    state: Arc<RwLock<SessionState>>,
    /// Minimum delay between requests when rate limiting is enabled (`None` = off).
    rate_limit: Arc<RwLock<Option<Duration>>>,
    /// Timestamp of the last dispatched request (for rate limiting).
    last_request: Arc<Mutex<Option<Instant>>>,
}

/// A page of results from a paginated Robinhood endpoint.
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub(crate) struct Paginated<T> {
    #[serde(default = "Vec::new")]
    pub results: Vec<T>,
    #[serde(default)]
    pub next: Option<String>,
    #[serde(default)]
    pub previous: Option<String>,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

/// Builds a [`Client`], letting you tune the request identity headers.
///
/// By default the client uses the minimal upstream `robin_stocks` header set
/// (`User-Agent: *`), which logs in reliably. [`browser_headers`](Self::browser_headers)
/// opts into Chrome impersonation (which looks like the web client but tends to
/// get login rejected by anti-bot). The browser-identity setters below only
/// take effect in that mode.
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    user_agent: String,
    sec_ch_ua: String,
    sec_ch_ua_platform: String,
    accept_language: String,
    timezone: String,
    api_version: String,
    origin: String,
    referer: String,
    minimal: bool,
    extra_headers: Vec<(String, String)>,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        ClientBuilder {
            user_agent: DEFAULT_USER_AGENT.to_string(),
            sec_ch_ua: DEFAULT_SEC_CH_UA.to_string(),
            sec_ch_ua_platform: DEFAULT_SEC_CH_UA_PLATFORM.to_string(),
            accept_language: DEFAULT_ACCEPT_LANGUAGE.to_string(),
            timezone: DEFAULT_TIMEZONE.to_string(),
            api_version: ROBINHOOD_API_VERSION.to_string(),
            origin: ROBINHOOD_ORIGIN.to_string(),
            referer: ROBINHOOD_REFERER.to_string(),
            // Minimal upstream identity by default: impersonating the browser
            // (Chrome UA over a non-Chrome TLS stack) gets anti-bot-flagged at
            // the login endpoint and is rejected with a fake credential error.
            minimal: true,
            extra_headers: Vec::new(),
        }
    }
}

impl ClientBuilder {
    /// Overrides the `User-Agent`. Keep it consistent with [`sec_ch_ua`](Self::sec_ch_ua).
    pub fn user_agent(mut self, value: impl Into<String>) -> Self {
        self.user_agent = value.into();
        self
    }

    /// Overrides the `sec-ch-ua` client-hint (should match the user agent).
    pub fn sec_ch_ua(mut self, value: impl Into<String>) -> Self {
        self.sec_ch_ua = value.into();
        self
    }

    /// Overrides the `sec-ch-ua-platform` client-hint, e.g. `"\"macOS\""`.
    pub fn platform(mut self, value: impl Into<String>) -> Self {
        self.sec_ch_ua_platform = value.into();
        self
    }

    /// Overrides the `Accept-Language` header.
    pub fn accept_language(mut self, value: impl Into<String>) -> Self {
        self.accept_language = value.into();
        self
    }

    /// Sets the IANA timezone sent as `x-timezone-id` (e.g. `"America/Los_Angeles"`).
    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = value.into();
        self
    }

    /// Overrides the `X-Robinhood-API-Version` header.
    pub fn api_version(mut self, value: impl Into<String>) -> Self {
        self.api_version = value.into();
        self
    }

    /// Adds or overrides an arbitrary default header.
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.extra_headers.push((name.into(), value.into()));
        self
    }

    /// Uses the minimal upstream `robin_stocks` header set (`User-Agent: *`, no
    /// `Origin`/`Referer`/`sec-*` browser headers). This is the **default**.
    ///
    /// It matches upstream exactly and logs in reliably. See
    /// [`browser_headers`](Self::browser_headers) for the alternative.
    pub fn minimal_headers(mut self) -> Self {
        self.minimal = true;
        self
    }

    /// Opts into the browser-impersonation header set (Chrome `User-Agent`,
    /// `sec-ch-ua*`, `sec-fetch-*`, `Origin`/`Referer`, ...).
    ///
    /// ⚠️ This makes data requests look like the web client, but Robinhood's
    /// anti-bot tends to **reject login** with these headers (claiming Chrome
    /// over a non-Chrome TLS stack is detected as impersonation), returning a
    /// fake "Unable to log in with provided credentials". Prefer logging in with
    /// the default minimal identity; only switch to this after you have a valid
    /// cached session, and only if you understand the trade-off.
    pub fn browser_headers(mut self) -> Self {
        self.minimal = false;
        self
    }

    /// Builds the [`Client`].
    pub fn build(self) -> Client {
        let mut headers = HeaderMap::new();
        {
            let mut set = |name: &'static str, value: &str| {
                if let Ok(v) = HeaderValue::from_str(value) {
                    headers.insert(name, v);
                }
            };
            if self.minimal {
                // Exactly the upstream robin_stocks header set, minus a manual
                // Accept-Encoding (left to reqwest so decompression still works)
                // and the HTTP/1.1-only `Connection` header (illegal over h2).
                set("accept", "*/*");
                set("accept-language", "en-US,en;q=1");
                set(
                    "content-type",
                    "application/x-www-form-urlencoded; charset=utf-8",
                );
                set("x-robinhood-api-version", &self.api_version);
                set("user-agent", "*");
            } else {
                // Order mirrors the Robinhood web client's fetch requests. We do
                // NOT set a default Content-Type — browsers don't send one on
                // GET, and `.form()`/`.json()` set the right one per request.
                // Accept-Encoding is left to reqwest so automatic
                // gzip/deflate/br/zstd decoding works (and advertises the same
                // encodings Chrome does).
                set("accept", "*/*");
                set("accept-language", &self.accept_language);
                set("user-agent", &self.user_agent);
                set("origin", &self.origin);
                set("referer", &self.referer);
                set("sec-ch-ua", &self.sec_ch_ua);
                set("sec-ch-ua-mobile", "?0");
                set("sec-ch-ua-platform", &self.sec_ch_ua_platform);
                set("sec-fetch-dest", "empty");
                set("sec-fetch-mode", "cors");
                set("sec-fetch-site", "same-site");
                set("priority", "u=1, i");
                set("dnt", "1");
                set("x-hyper-ex", "enabled");
                set("x-robinhood-api-version", &self.api_version);
                set("x-timezone-id", &self.timezone);
            }
        }
        for (name, value) in &self.extra_headers {
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(name.as_bytes()),
                HeaderValue::from_str(value),
            ) {
                headers.insert(name, value);
            }
        }

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .expect("failed to build reqwest client");

        Client {
            http,
            state: Arc::new(RwLock::new(SessionState::default())),
            rate_limit: Arc::new(RwLock::new(None)),
            last_request: Arc::new(Mutex::new(None)),
        }
    }
}

impl Client {
    /// Builds a new client with browser-like default headers.
    pub fn new() -> Self {
        ClientBuilder::default().build()
    }

    /// Returns a [`ClientBuilder`] for customizing the identity headers.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// Builds a client from an existing `reqwest::Client` (advanced; you are
    /// responsible for setting appropriate default headers).
    pub fn from_http(http: reqwest::Client) -> Self {
        Client {
            http,
            state: Arc::new(RwLock::new(SessionState::default())),
            rate_limit: Arc::new(RwLock::new(None)),
            last_request: Arc::new(Mutex::new(None)),
        }
    }

    /// Returns whether [`Client::login`](crate::Client::login) has succeeded.
    pub async fn is_logged_in(&self) -> bool {
        self.state.read().await.logged_in
    }

    // ----- internal session helpers (mirror set_login_state/update_session) ---

    pub(crate) async fn set_login_state(&self, logged_in: bool) {
        self.state.write().await.logged_in = logged_in;
    }

    pub(crate) async fn set_authorization(&self, value: Option<String>) {
        self.state.write().await.authorization = value;
    }

    pub(crate) async fn set_device_token(&self, token: Option<String>) {
        self.state.write().await.device_token = token;
    }

    pub(crate) async fn require_login(&self, func: &'static str) -> Result<()> {
        if self.state.read().await.logged_in {
            Ok(())
        } else {
            Err(Error::NotLoggedIn(func))
        }
    }

    /// Enables client-side rate limiting: at least `delay` between requests.
    pub async fn enable_rate_limiting(&self, delay: Duration) {
        *self.rate_limit.write().await = Some(delay);
    }

    /// Disables client-side rate limiting.
    pub async fn disable_rate_limiting(&self) {
        *self.rate_limit.write().await = None;
    }

    /// Sleeps if needed to honour the configured rate limit (no-op when off).
    async fn throttle(&self) {
        let delay = *self.rate_limit.read().await;
        let Some(delay) = delay else {
            return;
        };
        let mut last = self.last_request.lock().await;
        if let Some(prev) = *last {
            let elapsed = prev.elapsed();
            if elapsed < delay {
                tokio::time::sleep(delay - elapsed).await;
            }
        }
        *last = Some(Instant::now());
    }

    /// Adds the `Authorization` header (if present) and applies rate limiting.
    ///
    /// Every network send funnels through here, so throttling here covers all
    /// request paths.
    async fn authorize(&self, rb: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        self.throttle().await;
        if let Some(auth) = &self.state.read().await.authorization {
            rb.header(header::AUTHORIZATION, auth)
        } else {
            rb
        }
    }

    // ----------------------------- GET helpers -------------------------------

    /// Equivalent of `request_get(url, 'regular', payload)` → deserializes the
    /// whole JSON body into `T`.
    pub(crate) async fn get_regular<T: DeserializeOwned>(
        &self,
        url: &str,
        query: &[(&str, &str)],
    ) -> Result<T> {
        let value = self.get_value(url, query).await?;
        Ok(serde_json::from_value(value)?)
    }

    /// Equivalent of `request_get(url, 'regular', payload)` returning the raw
    /// JSON value (used where the response shape is dynamic).
    pub(crate) async fn get_value(
        &self,
        url: &str,
        query: &[(&str, &str)],
    ) -> Result<serde_json::Value> {
        self.get_value_with_headers(url, query, &[]).await
    }

    /// Like [`Client::get_value`] but adds extra per-request headers (e.g. the
    /// `Rh-Contract-Protected` header required by the futures endpoints).
    pub(crate) async fn get_value_with_headers(
        &self,
        url: &str,
        query: &[(&str, &str)],
        headers: &[(&str, &str)],
    ) -> Result<serde_json::Value> {
        let mut rb = self.http.get(url);
        if !query.is_empty() {
            rb = rb.query(query);
        }
        for (name, value) in headers {
            rb = rb.header(*name, *value);
        }
        let rb = self.authorize(rb).await;
        let resp = rb.send().await?;
        Self::json_or_err(resp).await
    }

    /// Equivalent of `request_get(url, 'results', payload)` → `data['results']`.
    ///
    /// `null` entries inside `results` are dropped (matches the upstream
    /// behaviour for quotes/fundamentals with invalid tickers).
    pub(crate) async fn get_results<T: DeserializeOwned>(
        &self,
        url: &str,
        query: &[(&str, &str)],
    ) -> Result<Vec<T>> {
        let page: Paginated<Option<T>> = self.get_regular(url, query).await?;
        Ok(page.results.into_iter().flatten().collect())
    }

    /// Like [`Client::get_results`] but keeps `null` entries as `None` so the
    /// caller can align results positionally with the input (e.g. fundamentals).
    pub(crate) async fn get_results_optional<T: DeserializeOwned>(
        &self,
        url: &str,
        query: &[(&str, &str)],
    ) -> Result<Vec<Option<T>>> {
        let page: Paginated<Option<T>> = self.get_regular(url, query).await?;
        Ok(page.results)
    }

    /// Equivalent of `request_get(url, 'pagination', payload)` → follows every
    /// `next` page and concatenates `results`.
    pub(crate) async fn get_paginated<T: DeserializeOwned>(
        &self,
        url: &str,
        query: &[(&str, &str)],
    ) -> Result<Vec<T>> {
        let mut page: Paginated<Option<T>> = self.get_regular(url, query).await?;
        let mut out: Vec<T> = page.results.drain(..).flatten().collect();

        let mut counter = 2;
        while let Some(next) = page.next.take() {
            log::debug!("loading page {counter} ...");
            let rb = self.authorize(self.http.get(&next)).await;
            let resp = rb.send().await?;
            page = Self::json_or_err(resp).await.and_then(|v| {
                serde_json::from_value::<Paginated<Option<T>>>(v).map_err(Error::from)
            })?;
            out.extend(page.results.drain(..).flatten());
            counter += 1;
        }
        Ok(out)
    }

    /// Equivalent of `request_get(url, 'indexzero', payload)` → `results[0]`.
    pub(crate) async fn get_indexzero<T: DeserializeOwned>(
        &self,
        url: &str,
        query: &[(&str, &str)],
    ) -> Result<Option<T>> {
        let page: Paginated<T> = self.get_regular(url, query).await?;
        Ok(page.results.into_iter().next())
    }

    /// Equivalent of `request_document(url)` → raw response bytes (for PDFs).
    pub(crate) async fn get_bytes(&self, url: &str) -> Result<Vec<u8>> {
        let rb = self.authorize(self.http.get(url)).await;
        let resp = rb.send().await?;
        let resp = resp.error_for_status()?;
        Ok(resp.bytes().await?.to_vec())
    }

    // ----------------------------- POST helpers ------------------------------

    /// Form-encoded POST → deserialize success body into `T`. Non-2xx → error.
    pub(crate) async fn post_form<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<T> {
        let value = self.post_form_value(url, body).await?;
        Ok(serde_json::from_value(value)?)
    }

    /// JSON POST → deserialize success body into `T`. Non-2xx → error.
    pub(crate) async fn post_json<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<T> {
        let value = self.post_json_value(url, body).await?;
        Ok(serde_json::from_value(value)?)
    }

    /// Form-encoded POST returning raw JSON; non-2xx → error.
    pub(crate) async fn post_form_value<B: Serialize + ?Sized>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<serde_json::Value> {
        let rb = self.authorize(self.http.post(url).form(body)).await;
        let resp = rb.send().await?;
        Self::json_or_err(resp).await
    }

    /// JSON POST returning raw JSON; non-2xx → error.
    pub(crate) async fn post_json_value<B: Serialize + ?Sized>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<serde_json::Value> {
        let rb = self.authorize(self.http.post(url).json(body)).await;
        let resp = rb.send().await?;
        Self::json_or_err(resp).await
    }

    /// JSON PATCH returning raw JSON; non-2xx → error (recurring investments).
    pub(crate) async fn patch_json_value<B: Serialize + ?Sized>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<serde_json::Value> {
        let rb = self.authorize(self.http.patch(url).json(body)).await;
        let resp = rb.send().await?;
        Self::json_or_err(resp).await
    }

    /// A POST with an empty body (used by cancel endpoints). Non-2xx → error.
    pub(crate) async fn post_empty_value(&self, url: &str) -> Result<serde_json::Value> {
        let rb = self.authorize(self.http.post(url)).await;
        let resp = rb.send().await?;
        Self::json_or_err(resp).await
    }

    /// A "permissive" POST mirroring upstream `request_post`: a curated set of
    /// status codes (incl. 400/401/402/403) is treated as success and the JSON
    /// body is returned. Used by login where 4xx carries `mfa_required` etc.
    pub(crate) async fn post_form_permissive<B: Serialize + ?Sized>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<serde_json::Value> {
        let rb = self.authorize(self.http.post(url).form(body)).await;
        self.send_permissive(rb).await
    }

    /// JSON variant of [`Client::post_form_permissive`].
    pub(crate) async fn post_json_permissive<B: Serialize + ?Sized>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<serde_json::Value> {
        let rb = self.authorize(self.http.post(url).json(body)).await;
        self.send_permissive(rb).await
    }

    /// Equivalent of `request_delete(url)`; non-2xx → error.
    #[allow(dead_code)]
    pub(crate) async fn delete(&self, url: &str) -> Result<()> {
        let rb = self.authorize(self.http.delete(url)).await;
        let resp = rb.send().await?;
        resp.error_for_status()?;
        Ok(())
    }

    // ----------------------------- internals ---------------------------------

    async fn send_permissive(&self, rb: reqwest::RequestBuilder) -> Result<serde_json::Value> {
        let resp = rb.send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !PERMISSIVE_STATUSES.contains(&status.as_u16()) {
            return Err(Error::Api {
                status: status.as_u16(),
                body: text,
            });
        }
        if text.trim().is_empty() {
            return Ok(serde_json::Value::Null);
        }
        Ok(serde_json::from_str(&text)?)
    }

    /// Reads a response, returning the parsed JSON on 2xx or [`Error::Api`].
    async fn json_or_err(resp: reqwest::Response) -> Result<serde_json::Value> {
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(Error::Api {
                status: status.as_u16(),
                body: text,
            });
        }
        if text.trim().is_empty() {
            return Ok(serde_json::Value::Null);
        }
        Ok(serde_json::from_str(&text)?)
    }
}
