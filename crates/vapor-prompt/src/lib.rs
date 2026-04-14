//! # vapor-prompt
//!
//! Output token compression via system prompt injection, API parameter
//! mutation, and adaptive mode detection.
//!
//! All mechanisms are request-side only — they cause the model to generate
//! fewer tokens. Response-side filtering was removed because it doesn't
//! reduce billed tokens.

pub mod api_params;
pub mod mode_detector;
pub mod model_tuning;
pub mod prompt_injector;
