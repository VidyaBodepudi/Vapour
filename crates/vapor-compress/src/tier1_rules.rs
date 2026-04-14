use vapor_core::types::CompressionProfile;

/// Tier 1: Rules-based compression.
///
/// Pattern matching, deduplication, stop word removal (profile-dependent),
/// boilerplate removal. Pure rule-based, no models.
pub fn apply_rules(text: &str, profile: CompressionProfile) -> String {
    let mut result = text.to_string();
    result = remove_boilerplate(&result);
    if profile != CompressionProfile::Code {
        result = remove_stop_words(&result);
    }
    result = deduplicate_sentences(&result);
    result
}

/// Remove common LLM boilerplate phrases.
fn remove_boilerplate(text: &str) -> String {
    let boilerplate = [
        "As an AI language model",
        "I'd be happy to help",
        "Sure! I'd be happy to",
        "I hope this helps",
        "Let me know if you have any questions",
        "Feel free to ask",
        "Is there anything else",
    ];
    let mut result = text.to_string();
    for phrase in &boilerplate {
        result = result.replace(phrase, "");
    }
    result
}

/// Simple stop word removal (skipped for Code profile).
fn remove_stop_words(text: &str) -> String {
    // Conservative: only remove the lowest-info stop words
    let stops = ["the", "a", "an", "is", "are", "was", "were", "be", "been",
                  "being", "have", "has", "had", "do", "does", "did",
                  "very", "really", "quite", "just", "also"];

    text.split_whitespace()
        .filter(|word| {
            let lower = word.to_lowercase();
            let bare = lower.trim_matches(|c: char| !c.is_alphanumeric());
            !stops.contains(&bare)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Simple sentence-level deduplication using exact match.
fn deduplicate_sentences(text: &str) -> String {
    let mut seen = std::collections::HashSet::new();
    text.split('.')
        .filter(|sentence| {
            let trimmed = sentence.trim();
            if trimmed.is_empty() { return false; }
            seen.insert(trimmed.to_string())
        })
        .collect::<Vec<_>>()
        .join(". ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_boilerplate_removal() {
        let input = "As an AI language model, I can help you with Rust.";
        let output = remove_boilerplate(input);
        assert!(!output.contains("As an AI language model"));
        assert!(output.contains("Rust"));
    }

    #[test]
    fn test_dedup() {
        let input = "Rust is fast. Rust is safe. Rust is fast.";
        let output = deduplicate_sentences(input);
        // Should remove the duplicate "Rust is fast"
        assert!(output.matches("Rust is fast").count() <= 1);
    }
}
