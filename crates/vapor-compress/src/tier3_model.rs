/// Tier 3: Optional ONNX model for token importance scoring.
///
/// Feature-gated behind `#[cfg(feature = "onnx")]`.
/// When disabled, compression falls back to Tier 1 + Tier 2 only.

#[cfg(feature = "onnx")]
pub fn score_with_model(_text: &str) -> Vec<f32> {
    // TODO: Load ONNX model and run token classification inference
    Vec::new()
}
