![Laravel Rust Webflow](banners/laravel-rust-webflow.png)

# Laravel Rust Webflow

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-webflow?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-webflow/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-webflow/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-webflow/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-webflow?style=flat-square)](LICENSE.md)

[Webflow](https://webflow.com/) Data API v2 client for [Laravel for Rust](https://laravel.com/rust): sites and publishing, CMS collections and items, forms and submissions.

Rust port of [jeffersongoncalves/laravel-webflow](https://github.com/jeffersongoncalves/laravel-webflow). Failures are `Err` with the same `Webflow API error (HTTP <status>): <detail>` message.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-webflow = { git = "https://github.com/jeffersongoncalves/laravel-rust-webflow" }
```

```rust
providers.add(laravel_rust_webflow::WebflowServiceProvider);
```

| Env | Default | |
|---|---|---|
| `WEBFLOW_API_TOKEN` | empty | Site or workspace API token |
| `WEBFLOW_BASE_URL` | `https://api.webflow.com/v2` | |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_webflow::Webflow;
use serde_json::json;

async fn blog(webflow: Inject<Webflow>) -> laravel::Result<()> {
    let item = webflow
        .create_collection_item("col_123", json!({ "name": "Hello world", "slug": "hello-world" }), false, false)
        .await?;
    let id = item["id"].as_str().unwrap_or_default();
    webflow.publish_collection_items("col_123", &[id]).await?;
    let submissions = webflow.form_submissions("form_123", Some(50), None).await?;
    Ok(())
}
```

| Call | |
|---|---|
| `sites()`, `site(id)`, `publish_site(id, custom_domains, webflow_subdomain)` | |
| `collections(site)`, `collection_items(collection, limit, offset)`, `collection_item(collection, item)` | |
| `create_collection_item(collection, field_data, draft, archived)`, `update_collection_item`, `publish_collection_items` | |
| `forms(site)`, `form_submissions(form, limit, offset)` | |

Every call returns the API's JSON as `serde_json::Value`; `get/post/patch` reach any other endpoint.

## Errors

`Result<Value, WebflowError>`: `Api { status, message, body }`, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
