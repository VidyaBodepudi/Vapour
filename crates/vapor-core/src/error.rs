use thiserror::Error;

/// Unified error type for all Vapor operations.
///
/// All pipeline stages catch errors and fall back to passthrough —
/// Vapor must never block or break a request.
#[derive(Error, Debug)]
pub enum TajError {
    // ── Core errors ──────────────────────────────────────────────
    #[error("Config error: {0}")]
    Config(String),

    #[error("Config file not found: {0}")]
    ConfigNotFound(String),

    #[error("Invalid config value for '{key}': {reason}")]
    ConfigInvalid { key: String, reason: String },

    // ── Detection + parsing ──────────────────────────────────────
    #[error("Provider detection failed for URL: {0}")]
    ProviderDetection(String),

    #[error("Failed to parse request body: {0}")]
    BodyParse(String),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    // ── Tokenizer errors ─────────────────────────────────────────
    #[error("Tokenizer error: {0}")]
    Tokenizer(String),

    // ── Compress (input compression) ────────────────────────────────
    #[error("Compress compression error: {0}")]
    Compression(String),

    #[error("Delta cache error: {0}")]
    DeltaCache(String),

    #[error("Tool routing error: {0}")]
    ToolRouting(String),

    #[error("Budget optimization error: {0}")]
    BudgetOptimizer(String),

    // ── Vapor (output compression) ───────────────────────────────
    #[error("Vapor injection error: {0}")]
    VaporInjection(String),

    #[error("Mode detection error: {0}")]
    ModeDetection(String),

    // ── Proxy / network ──────────────────────────────────────────
    #[error("Proxy forwarding error: {0}")]
    ProxyForward(String),

    #[error("HTTP error: {0}")]
    Http(String),

    // ── Storage ──────────────────────────────────────────────────
    #[error("Metrics database error: {0}")]
    Metrics(String),

    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    // ── I/O ──────────────────────────────────────────────────────
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type alias for Vapor operations.
pub type TajResult<T> = Result<T, TajError>;
