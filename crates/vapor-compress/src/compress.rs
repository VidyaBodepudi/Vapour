//! Stage 3: Compression orchestrator.
//!
//! Chains Tier 1 (rules) → Tier 2 (BNSI) → Tier 3 (optional ONNX)
//! and collects per-tier savings metrics.

use vapor_core::types::CompressionProfile;

pub fn compress(text: &str, profile: CompressionProfile) -> String {
    let mut result = crate::tier1_rules::apply_rules(text, profile);
    result = crate::tier2_ngram::score_and_filter(&result, profile);
    // Tier 3 is feature-gated and optional
    result
}
