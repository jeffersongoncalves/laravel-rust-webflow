//! Webflow Data API v2 client for Laravel for Rust: sites and publishing, CMS collections and
//! items, forms and submissions.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Value, json};

/// Package config, read from `WEBFLOW_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebflowConfig {
    /// Site or workspace API token, `WEBFLOW_API_TOKEN`.
    pub token: String,
    /// `WEBFLOW_BASE_URL`, default `https://api.webflow.com/v2`.
    pub base_url: String,
}

impl Default for WebflowConfig {
    fn default() -> Self {
        Self {
            token: String::new(),
            base_url: "https://api.webflow.com/v2".into(),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum WebflowError {
    /// Webflow refused the call: `Webflow API error (HTTP <status>): <message|error|body>`, the
    /// HTTP status and the decoded body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for WebflowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "Webflow request failed: {error}"),
        }
    }
}

impl std::error::Error for WebflowError {}

pub type Result<T> = std::result::Result<T, WebflowError>;

fn paging(limit: Option<u32>, offset: Option<u32>) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    query.extend(limit.map(|n| ("limit", n.to_string())));
    query.extend(offset.map(|n| ("offset", n.to_string())));
    query
}

/// Webflow Data API v2 client.
#[derive(Debug, Clone, Default)]
pub struct Webflow {
    config: WebflowConfig,
}

#[allow(clippy::missing_errors_doc)]
impl Webflow {
    #[must_use]
    pub fn new(config: WebflowConfig) -> Self {
        Self { config }
    }

    async fn send(&self, request: impl FnOnce(PendingRequest) -> PendingRequest) -> Result<Value> {
        let pending = PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .token(&self.config.token)
            .accept_json();
        let response = request(pending).send().await.map_err(WebflowError::Http)?;
        let text = response.text().into_owned();
        let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if response.failed() {
            let status = response.status().as_u16();
            let detail = body["message"]
                .as_str()
                .or_else(|| body["error"].as_str())
                .unwrap_or(&text);
            return Err(WebflowError::Api {
                status,
                message: format!("Webflow API error (HTTP {status}): {detail}"),
                body,
            });
        }
        Ok(body)
    }

    pub async fn get(&self, path: &str, query: Vec<(&str, String)>) -> Result<Value> {
        self.send(|r| r.get(path).query(query)).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Result<Value> {
        self.send(|r| r.post(path).json(body)).await
    }

    pub async fn patch(&self, path: &str, body: Value) -> Result<Value> {
        self.send(|r| r.patch(path).json(body)).await
    }

    pub async fn sites(&self) -> Result<Value> {
        self.get("/sites", Vec::new()).await
    }

    pub async fn site(&self, site_id: &str) -> Result<Value> {
        self.get(&format!("/sites/{site_id}"), Vec::new()).await
    }

    /// Publish to custom domain ids and/or the `webflow.io` subdomain.
    pub async fn publish_site(
        &self,
        site_id: &str,
        custom_domains: &[&str],
        webflow_subdomain: bool,
    ) -> Result<Value> {
        self.post(
            &format!("/sites/{site_id}/publish"),
            json!({ "customDomains": custom_domains, "publishToWebflowSubdomain": webflow_subdomain }),
        )
        .await
    }

    pub async fn collections(&self, site_id: &str) -> Result<Value> {
        self.get(&format!("/sites/{site_id}/collections"), Vec::new())
            .await
    }

    pub async fn collection_items(
        &self,
        collection_id: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Value> {
        self.get(
            &format!("/collections/{collection_id}/items"),
            paging(limit, offset),
        )
        .await
    }

    pub async fn collection_item(&self, collection_id: &str, item_id: &str) -> Result<Value> {
        self.get(
            &format!("/collections/{collection_id}/items/{item_id}"),
            Vec::new(),
        )
        .await
    }

    /// `field_data` keyed by field slug (`name`, `slug`, ...).
    pub async fn create_collection_item(
        &self,
        collection_id: &str,
        field_data: Value,
        is_draft: bool,
        is_archived: bool,
    ) -> Result<Value> {
        self.post(
            &format!("/collections/{collection_id}/items"),
            json!({ "fieldData": field_data, "isDraft": is_draft, "isArchived": is_archived }),
        )
        .await
    }

    pub async fn update_collection_item(
        &self,
        collection_id: &str,
        item_id: &str,
        field_data: Value,
    ) -> Result<Value> {
        self.patch(
            &format!("/collections/{collection_id}/items/{item_id}"),
            json!({ "fieldData": field_data }),
        )
        .await
    }

    pub async fn publish_collection_items(
        &self,
        collection_id: &str,
        item_ids: &[&str],
    ) -> Result<Value> {
        self.post(
            &format!("/collections/{collection_id}/items/publish"),
            json!({ "itemIds": item_ids }),
        )
        .await
    }

    pub async fn forms(&self, site_id: &str) -> Result<Value> {
        self.get(&format!("/sites/{site_id}/forms"), Vec::new())
            .await
    }

    pub async fn form_submissions(
        &self,
        form_id: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Value> {
        self.get(
            &format!("/forms/{form_id}/submissions"),
            paging(limit, offset),
        )
        .await
    }
}

/// Reads `WEBFLOW_*` and registers a shared [`Webflow`] (`Inject<Webflow>`).
pub struct WebflowServiceProvider;

impl ServiceProvider for WebflowServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = WebflowConfig::default();
        config.set(WebflowConfig {
            token: env.get("WEBFLOW_API_TOKEN").unwrap_or_default(),
            base_url: env
                .get::<String>("WEBFLOW_BASE_URL")
                .filter(|v| !v.is_empty())
                .unwrap_or(defaults.base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<WebflowConfig>().clone();
        app.instance(Webflow::new(config));
    }
}
