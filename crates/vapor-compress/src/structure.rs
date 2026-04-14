// Stage 2: Structural analysis — detect content format and domain.
//
// Returns a compression profile that guides downstream stages on
// how aggressively to compress.

use vapor_core::types::CompressionProfile;

/// Detect the compression profile for a piece of content.
pub fn detect_profile(content: &str) -> CompressionProfile {
    if looks_like_code(content) {
        CompressionProfile::Code
    } else if looks_like_data(content) {
        CompressionProfile::Data
    } else if looks_like_documentation(content) {
        CompressionProfile::Documentation
    } else if looks_like_reasoning(content) {
        CompressionProfile::Reasoning
    } else {
        CompressionProfile::Conversation
    }
}

fn looks_like_code(text: &str) -> bool {
    let code_indicators = [
        "fn ", "pub ", "impl ", "struct ", "enum ", "let ", "mut ",  // Rust
        "def ", "class ", "import ", "from ",                        // Python
        "function ", "const ", "var ", "=>",                         // JS/TS
        "func ", "package ",                                         // Go
        "```",                                                       // Markdown code fence
    ];
    let count = code_indicators.iter().filter(|i| text.contains(*i)).count();
    count >= 2
}

fn looks_like_data(text: &str) -> bool {
    let trimmed = text.trim();
    (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']'))
}

fn looks_like_documentation(text: &str) -> bool {
    let doc_indicators = ["# ", "## ", "### ", "---", "- ", "* "];
    let count = doc_indicators.iter().filter(|i| text.contains(*i)).count();
    count >= 3
}

fn looks_like_reasoning(text: &str) -> bool {
    let reasoning_indicators = [
        "because", "therefore", "however", "considering",
        "on the other hand", "let's think", "step by step",
    ];
    let count = reasoning_indicators.iter()
        .filter(|i| text.to_lowercase().contains(*i)).count();
    count >= 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_code() {
        let code = "fn main() {\n    let x = 42;\n    println!(\"{}\", x);\n}";
        assert_eq!(detect_profile(code), CompressionProfile::Code);
    }

    #[test]
    fn test_detect_data() {
        let json = r#"{"name": "Alice", "age": 30}"#;
        assert_eq!(detect_profile(json), CompressionProfile::Data);
    }

    #[test]
    fn test_detect_conversation() {
        let text = "What do you think about using Rust for this project?";
        assert_eq!(detect_profile(text), CompressionProfile::Conversation);
    }
}
