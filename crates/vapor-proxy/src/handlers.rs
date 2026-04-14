use axum::{
    body::Body,
    http::{Response, StatusCode},
};

/// Health check handler at GET /healthz
pub async fn health_check() -> Response<Body> {
    Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::json!({
                "status": "ok",
                "service": "vapor",
                "version": env!("CARGO_PKG_VERSION"),
            })
            .to_string(),
        ))
        .unwrap()
}

/// Stats endpoint at GET /stats
pub async fn stats_handler() -> Response<Body> {
    // TODO: Query MetricsStore for actual stats
    Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::json!({
                "status": "ok",
                "message": "Stats endpoint - connect MetricsStore in Phase 5",
            })
            .to_string(),
        ))
        .unwrap()
}
