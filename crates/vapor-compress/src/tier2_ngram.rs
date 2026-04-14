use vapor_core::types::CompressionProfile;

/// Score tokens and filter low-information ones based on n-gram statistics.
///
/// Uses precomputed n-gram frequency tables. Currently a stub that
/// returns input unchanged until n-gram tables are trained (safe fallback).
pub fn score_and_filter(text: &str, _profile: CompressionProfile) -> String {
    // TODO: Implement BNSI scoring with n-gram lookup
    text.to_string()
}
