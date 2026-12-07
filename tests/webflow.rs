use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_webflow::{Webflow, WebflowConfig, WebflowError};
use serde_json::{Value, json};

fn webflow() -> Webflow {
    Webflow::new(WebflowConfig {
        token: "wf_tok".into(),
        ..WebflowConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn calls_the_api() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "items": [] }));
            let webflow = webflow();
            webflow.collection_items("col1", Some(20), None).await?;
            webflow.create_collection_item("col1", json!({ "name": "Hello", "slug": "hello" }), true, false).await?;
            webflow.update_collection_item("col1", "it1", json!({ "name": "Hi" })).await?;
            webflow.publish_site("site1", &["dom1"], true).await?;

            let sent = http.sent();
            assert_eq!(sent[0].url(), "https://api.webflow.com/v2/collections/col1/items?limit=20");
            assert_eq!(sent[0].header("authorization"), Some("Bearer wf_tok"));
            assert_eq!(
                sent[1].json::<Value>().unwrap(),
                json!({ "fieldData": { "name": "Hello", "slug": "hello" }, "isDraft": true, "isArchived": false })
            );
            assert_eq!(sent[2].method(), "PATCH");
            assert_eq!(
                sent[3].json::<Value>().unwrap(),
                json!({ "customDomains": ["dom1"], "publishToWebflowSubdomain": true })
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn reports_errors() {
    app()
        .scope(async || {
            let _http = client::fake()
                .with(
                    "*/sites",
                    client::response()
                        .status(401)
                        .json(json!({ "message": "Request not authorized" })),
                )
                .with("*", client::response().status(502).body("Bad Gateway"));
            let webflow = webflow();
            match webflow.sites().await {
                Err(WebflowError::Api {
                    status, message, ..
                }) => {
                    assert_eq!(
                        (status, message.as_str()),
                        (401, "Webflow API error (HTTP 401): Request not authorized")
                    );
                }
                other => panic!("{other:?}"),
            }
            match webflow.forms("s1").await {
                Err(WebflowError::Api { message, .. }) => {
                    assert_eq!(message, "Webflow API error (HTTP 502): Bad Gateway")
                }
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
