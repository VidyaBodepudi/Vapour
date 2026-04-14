//! # vapor-core
//!
//! Shared types, configuration, provider detection, tokenization, and metrics
//! for the Vapor bidirectional token compression runtime.

pub mod config;
pub mod detect;
pub mod error;
pub mod metrics;
pub mod parser;
pub mod tokenizer;
pub mod types;

pub use config::Config;
pub use error::TajError;
pub use types::*;
