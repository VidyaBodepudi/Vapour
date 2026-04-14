//! # vapor-compress
//!
//! Input token compression engine — extractive pipeline that compresses
//! system prompts, tool definitions, conversation history, and user messages.

pub mod budget;
pub mod compress;
pub mod delta;
pub mod normalize;
pub mod pipeline;
pub mod structure;
pub mod tier1_rules;
pub mod tier2_ngram;
pub mod tier3_model;
pub mod tools;
