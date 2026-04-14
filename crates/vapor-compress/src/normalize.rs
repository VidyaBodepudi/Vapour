use regex::Regex;
use std::sync::LazyLock;

/// Stage 1: Normalize and clean input text.
///
/// Operations: filler phrase removal, whitespace collapse, encoding normalization,
/// model greeting removal, excessive politeness compression.
///
/// Invariant: output ⊆ input (extractive only — never generates new text).
pub fn normalize(text: &str) -> String {
    let mut result = text.to_string();
    result = remove_filler_phrases(&result);
    result = remove_model_greetings(&result);
    result = collapse_whitespace(&result);
    result
}

/// Remove common filler phrases that add no information.
fn remove_filler_phrases(text: &str) -> String {
    static FILLER_PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        let patterns = [
            r"(?i)\bI was wondering if\b",
            r"(?i)\bCould you please kindly\b",
            r"(?i)\bIt would be great if\b",
            r"(?i)\bI'm hoping that\b",
            r"(?i)\bPlease note that\b",
            r"(?i)\bAs you know\b",
            r"(?i)\bAs I mentioned\b",
            r"(?i)\bLet me explain\b",
            r"(?i)\bSo basically what I need is\b",
            r"(?i)\bThe thing is\b",
            r"(?i)\bThanks in advance\b",
            r"(?i)\bHope this helps\b",
            r"(?i)\bI would like to\b",
            r"(?i)\bIt's worth noting that\b",
            r"(?i)\bIt should be mentioned that\b",
            r"(?i)\bAs you may know\b",
            r"(?i)\bInterestingly enough\b",
        ];
        patterns.iter().map(|p| Regex::new(p).unwrap()).collect()
    });

    let mut result = text.to_string();
    for pattern in FILLER_PATTERNS.iter() {
        result = pattern.replace_all(&result, "").to_string();
    }
    result
}

/// Remove model name greetings ("Hi Claude!", "Hey GPT", "Hello Gemini").
fn remove_model_greetings(text: &str) -> String {
    static GREETING_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(hi|hey|hello|dear)\s+(claude|gpt|gemini|chatgpt|assistant)[!.,]?\s*")
            .unwrap()
    });
    GREETING_RE.replace(text, "").to_string()
}

/// Collapse multiple whitespace characters into single spaces/newlines.
fn collapse_whitespace(text: &str) -> String {
    static MULTI_SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t]+").unwrap());
    static MULTI_NEWLINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n{3,}").unwrap());

    let result = MULTI_SPACE.replace_all(text, " ");
    let result = MULTI_NEWLINE.replace_all(&result, "\n\n");
    result.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filler_removal() {
        let input = "I was wondering if you could help me with Rust.";
        let output = normalize(input);
        assert!(!output.contains("I was wondering if"));
        assert!(output.contains("you could help me with Rust"));
    }

    #[test]
    fn test_greeting_removal() {
        let input = "Hi Claude! Can you explain lifetimes?";
        let output = normalize(input);
        assert!(!output.contains("Hi Claude"));
        assert!(output.contains("Can you explain lifetimes"));
    }

    #[test]
    fn test_whitespace_collapse() {
        let input = "hello   world\n\n\n\nfoo";
        let output = collapse_whitespace(input);
        assert_eq!(output, "hello world\n\nfoo");
    }
}
