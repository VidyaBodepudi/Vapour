use crate::types::TokenizerType;

/// Count tokens for the given text using the specified tokenizer.
pub fn count_tokens(text: &str, tokenizer_type: TokenizerType) -> usize {
    match tokenizer_type {
        TokenizerType::O200kBase => count_tiktoken(text, "o200k_base"),
        TokenizerType::Cl100kBase => count_tiktoken(text, "cl100k_base"),
        TokenizerType::Approximate => count_approximate(text),
    }
}

/// Approximate token count: ~4 characters per token.
pub fn count_approximate(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    let char_estimate = text.len().div_ceil(4);
    let word_estimate = text.split_whitespace().count();
    (char_estimate + word_estimate) / 2
}

/// Count tokens using tiktoken-rs.
fn count_tiktoken(text: &str, encoding_name: &str) -> usize {
    match tiktoken_rs::get_bpe_from_model(encoding_name) {
        Ok(bpe) => bpe.encode_ordinary(text).len(),
        Err(_) => {
            tracing::warn!("Failed to load tiktoken '{}', using approximate", encoding_name);
            count_approximate(text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approximate_empty() {
        assert_eq!(count_approximate(""), 0);
    }

    #[test]
    fn test_approximate_short() {
        let count = count_approximate("Hello, world!");
        assert!(count > 0 && count < 10);
    }

    #[test]
    fn test_count_tokens_approximate_type() {
        let count = count_tokens("This is a test", TokenizerType::Approximate);
        assert!(count > 0);
    }
}
