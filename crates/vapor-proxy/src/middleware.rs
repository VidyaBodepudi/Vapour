use axum::{
    body::Body,
    extract::State,
    http::{Request, Response, StatusCode, Uri},
    routing::{any, get},
    Router,
};
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::limit::RequestBodyLimitLayer;

use vapor_core::config::Config;
use vapor_core::detect;
use vapor_core::parser;
use vapor_core::tokenizer;
use vapor_compress::pipeline::CompressPipeline;

use crate::forward;
use crate::handlers;

/// Shared application state across all request handlers.
pub struct AppState {
    pub config: Config,
    pub compress_pipeline: Mutex<CompressPipeline>,
    pub http_client: reqwest::Client,
}

/// Build the axum Router with all middleware layers.
pub fn build_router(config: Config) -> Router {
    let compress_pipeline = CompressPipeline::new(config.compress.clone());

    let http_client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("Failed to build HTTP client");

    let state = Arc::new(AppState {
        config,
        compress_pipeline: Mutex::new(compress_pipeline),
        http_client,
    });

    let body_limit = 10 * 1024 * 1024; // 10MB

    Router::new()
        .route("/healthz", get(handlers::health_check))
        .route("/vapor-stats", get(handlers::stats_handler))
        .route("/{*path}", any(proxy_handler))
        .layer(RequestBodyLimitLayer::new(body_limit))
        .with_state(state)
}

/// Main proxy handler — intercepts requests, applies Compress + Inject, forwards.
///
/// SAFETY: Any error at any stage → log error, forward original request unmodified.
async fn proxy_handler(
    State(state): State<Arc<AppState>>,
    req: Request<Body>,
) -> Response<Body> {
    // Extract the target URL from the original request
    let method = req.method().clone();
    let uri = req.uri().clone();
    let headers = req.headers().clone();

    // Read the full request body
    let body_bytes = match axum::body::to_bytes(req.into_body(), 10 * 1024 * 1024).await {
        Ok(bytes) => bytes,
        Err(e) => {
            tracing::error!("Failed to read request body: {}", e);
            return error_response(StatusCode::BAD_REQUEST, "Failed to read request body");
        }
    };

    // Determine the upstream URL
    let upstream_url = match resolve_upstream_url(&uri, &headers) {
        Some(url) => url,
        None => {
            tracing::warn!("Could not resolve upstream URL for: {}", uri);
            return error_response(StatusCode::BAD_GATEWAY, "Could not resolve upstream URL");
        }
    };

    let host = upstream_url
        .host_str()
        .unwrap_or("")
        .to_string();
    let url_path = upstream_url.path().to_string();

    // Try to parse as JSON for compression; if it fails, passthrough
    let final_body = match serde_json::from_slice::<serde_json::Value>(&body_bytes) {
        Ok(mut body_json) => {
            // Detect provider + model
            let target = detect::detect_target(&host, &url_path, &body_json);

            tracing::debug!(
                "Detected: provider={}, model={}, family={:?}",
                target.provider, target.model_name, target.family
            );

            // Parse request into sections
            match parser::parse_request_body(target.provider, &body_json) {
                Ok(mut sections) => {
                    let original_tokens: usize = sections.iter()
                        .map(|s| tokenizer::count_tokens(&s.content, target.tokenizer_type))
                        .sum();

                    // ── TRUNK: Compress input sections ──
                    if state.config.compress.enabled {
                        let mut pipeline = state.compress_pipeline.lock().await;
                        let _trunk_result = pipeline.process(&mut sections);
                    }

                    // ── VAPOR: Inject output compression prompt ──
                    if state.config.vapor.enabled {
                        let user_msg = sections.iter()
                            .find(|s| s.kind == vapor_core::SectionKind::User)
                            .map(|s| s.content.clone())
                            .unwrap_or_default();

                        vapor_prompt::prompt_injector::inject(
                            &mut sections,
                            &target,
                            &state.config.vapor,
                            &user_msg,
                        );

                        // Inject API parameters (stop_sequences, frequency_penalty)
                        vapor_prompt::api_params::inject_api_params(
                            &mut body_json,
                            &target,
                            &state.config.vapor,
                        );
                    }

                    // Reassemble the body
                    match parser::reassemble_body(target.provider, &sections, &body_json) {
                        Ok(reassembled) => {
                            let compressed_tokens: usize = sections.iter()
                                .map(|s| tokenizer::count_tokens(&s.content, target.tokenizer_type))
                                .sum();

                            let saved = original_tokens.saturating_sub(compressed_tokens);
                            if saved > 0 {
                                tracing::info!(
                                    "⚡ {} → {} tokens ({} saved, {:.0}% reduction) [{}]",
                                    original_tokens, compressed_tokens, saved,
                                    (saved as f64 / original_tokens as f64) * 100.0,
                                    target.model_name,
                                );
                            }

                            serde_json::to_vec(&reassembled).unwrap_or_else(|_| body_bytes.to_vec())
                        }
                        Err(e) => {
                            tracing::warn!("Reassembly failed, using original: {}", e);
                            body_bytes.to_vec()
                        }
                    }
                }
                Err(e) => {
                    tracing::debug!("Parse failed (passthrough): {}", e);
                    body_bytes.to_vec()
                }
            }
        }
        Err(_) => {
            // Not JSON — passthrough unmodified
            body_bytes.to_vec()
        }
    };

    // Forward to upstream
    forward::forward_request(
        &state.http_client,
        &method,
        &upstream_url,
        &headers,
        final_body,
    )
    .await
}

/// Resolve the upstream URL from the proxy request.
///
/// Supports both:
/// - Explicit proxy: full URL in the request line (http://api.openai.com/v1/...)
/// - Host header: relative path + Host header
fn resolve_upstream_url(
    uri: &Uri,
    headers: &axum::http::HeaderMap,
) -> Option<reqwest::Url> {
    // If the URI has a scheme+authority, it's an explicit proxy request
    if uri.scheme().is_some() {
        return reqwest::Url::parse(&uri.to_string()).ok();
    }

    // Otherwise, use the Host header to reconstruct the URL
    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())?;

    let scheme = "https"; // Default to HTTPS for LLM APIs
    let path_and_query = uri.path_and_query().map(|pq| pq.as_str()).unwrap_or("/");

    reqwest::Url::parse(&format!("{}://{}{}", scheme, host, path_and_query)).ok()
}

/// Create an error response.
fn error_response(status: StatusCode, message: &str) -> Response<Body> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::json!({"error": message}).to_string(),
        ))
        .unwrap_or_else(|_| {
            Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body(Body::empty())
                .unwrap()
        })
}
