use axum::body::Body;
use axum::http::{HeaderMap, Method, Response, StatusCode};

/// Forward a request to the upstream LLM provider and return the response.
///
/// This handles the actual TLS connection to the provider API.
/// If forwarding fails, returns a 502 Bad Gateway.
pub async fn forward_request(
    client: &reqwest::Client,
    method: &Method,
    url: &reqwest::Url,
    original_headers: &HeaderMap,
    body: Vec<u8>,
) -> Response<Body> {
    // Build the upstream request
    let mut req_builder = client.request(method.clone(), url.clone());

    // Forward relevant headers (skip hop-by-hop headers)
    for (key, value) in original_headers.iter() {
        let name = key.as_str().to_lowercase();
        // Skip hop-by-hop and proxy-specific headers
        if matches!(
            name.as_str(),
            "host"
                | "connection"
                | "proxy-connection"
                | "proxy-authenticate"
                | "proxy-authorization"
                | "transfer-encoding"
                | "upgrade"
                | "te"
                | "trailer"
                | "keep-alive"
        ) {
            continue;
        }
        req_builder = req_builder.header(key, value);
    }

    // Set content-length and body
    req_builder = req_builder
        .header("content-length", body.len().to_string())
        .body(body);

    // Send the request
    let response = match req_builder.send().await {
        Ok(resp) => resp,
        Err(e) => {
            tracing::error!("Upstream request failed: {}", e);
            return Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "error": {
                            "message": format!("Upstream request failed: {}", e),
                            "type": "proxy_error"
                        }
                    })
                    .to_string(),
                ))
                .unwrap();
        }
    };

    // Convert reqwest::Response → axum::Response
    let status = StatusCode::from_u16(response.status().as_u16())
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

    let mut builder = Response::builder().status(status);

    // Forward response headers
    for (key, value) in response.headers().iter() {
        let name = key.as_str().to_lowercase();
        // Skip hop-by-hop headers in response too
        if matches!(name.as_str(), "transfer-encoding" | "connection") {
            continue;
        }
        builder = builder.header(key, value);
    }

    // Stream the response body
    let response_bytes = match response.bytes().await {
        Ok(bytes) => bytes,
        Err(e) => {
            tracing::error!("Failed to read upstream response: {}", e);
            return Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .body(Body::from("Failed to read upstream response"))
                .unwrap();
        }
    };

    builder
        .body(Body::from(response_bytes))
        .unwrap_or_else(|_| {
            Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body(Body::empty())
                .unwrap()
        })
}
