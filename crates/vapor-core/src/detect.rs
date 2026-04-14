use crate::types::{ModelFamily, Provider, TargetModel, TokenizerType};

/// Detect the LLM provider from a request URL host.
pub fn detect_provider(host: &str) -> Provider {
    // Normalize: strip port, lowercase
    let host_lower = host.split(':').next().unwrap_or(host).to_lowercase();

    if host_lower.contains("api.openai.com") {
        Provider::OpenAI
    } else if host_lower.contains("api.anthropic.com") {
        Provider::Anthropic
    } else if host_lower.contains("generativelanguage.googleapis.com") {
        Provider::Google
    } else if host_lower.contains("openrouter.ai") {
        Provider::OpenRouter
    } else if host_lower.contains("api.deepseek.com") {
        Provider::DeepSeek
    } else {
        Provider::Unknown
    }
}

/// Extract the model name from a request body JSON and/or URL path.
///
/// - OpenAI/Anthropic/DeepSeek/OpenRouter: `body["model"]`
/// - Google Gemini: extracted from URL path `/models/{model}:generateContent`
pub fn extract_model_name(body: &serde_json::Value, url_path: &str) -> Option<String> {
    // Try JSON body first
    if let Some(model) = body.get("model").and_then(|v| v.as_str()) {
        return Some(model.to_string());
    }

    // Gemini: extract from URL path
    // Pattern: /v1beta/models/gemini-2.0-flash:generateContent
    if let Some(start) = url_path.find("/models/") {
        let after_models = &url_path[start + 8..];
        let model_name = after_models
            .split(':')
            .next()
            .unwrap_or(after_models)
            .split('/')
            .next()
            .unwrap_or(after_models);
        if !model_name.is_empty() {
            return Some(model_name.to_string());
        }
    }

    None
}

/// Classify a model name into its family (for Vapor per-model tuning).
pub fn classify_model_family(provider: Provider, model_name: &str) -> ModelFamily {
    let name = model_name.to_lowercase();

    match provider {
        Provider::OpenAI => {
            if name.starts_with("o1") || name.starts_with("o3") || name.starts_with("o4") {
                ModelFamily::ReasoningOpenAI
            } else {
                ModelFamily::GPT4
            }
        }
        Provider::Anthropic => {
            if name.contains("haiku") {
                ModelFamily::ClaudeHaiku
            } else {
                // Note: extended thinking is detected at the API parameter level,
                // not from the model name alone. Default to non-thinking.
                ModelFamily::Claude
            }
        }
        Provider::Google => {
            if name.contains("flash") {
                ModelFamily::GeminiFlash
            } else {
                ModelFamily::GeminiPro
            }
        }
        Provider::DeepSeek => {
            if name.contains("r1") {
                ModelFamily::DeepSeekR1
            } else {
                ModelFamily::DeepSeekV3
            }
        }
        Provider::OpenRouter => {
            // OpenRouter prefixes: "anthropic/claude-...", "openai/gpt-..."
            if let Some((_prefix, actual_model)) = name.split_once('/') {
                if actual_model.contains("claude") {
                    if actual_model.contains("haiku") {
                        ModelFamily::ClaudeHaiku
                    } else {
                        ModelFamily::Claude
                    }
                } else if actual_model.starts_with("o1")
                    || actual_model.starts_with("o3")
                    || actual_model.starts_with("o4")
                {
                    ModelFamily::ReasoningOpenAI
                } else if actual_model.contains("gpt") {
                    ModelFamily::GPT4
                } else if actual_model.contains("gemini") {
                    if actual_model.contains("flash") {
                        ModelFamily::GeminiFlash
                    } else {
                        ModelFamily::GeminiPro
                    }
                } else {
                    ModelFamily::Other
                }
            } else {
                ModelFamily::Other
            }
        }
        Provider::Unknown => ModelFamily::Other,
    }
}

/// Select the tokenizer type for a given model.
pub fn select_tokenizer(provider: Provider, model_name: &str) -> TokenizerType {
    let name = model_name.to_lowercase();

    match provider {
        Provider::OpenAI | Provider::OpenRouter => {
            if name.contains("gpt-4o")
                || name.starts_with("o1")
                || name.starts_with("o3")
                || name.starts_with("o4")
                || name.contains("gpt-4.1")
            {
                TokenizerType::O200kBase
            } else if name.contains("gpt-4") || name.contains("gpt-3.5") {
                TokenizerType::Cl100kBase
            } else {
                TokenizerType::Approximate
            }
        }
        // Non-OpenAI providers use approximate counting
        _ => TokenizerType::Approximate,
    }
}

/// Full detection pipeline: provider + model name + family + tokenizer.
pub fn detect_target(
    host: &str,
    url_path: &str,
    body: &serde_json::Value,
) -> TargetModel {
    let provider = detect_provider(host);
    let model_name = extract_model_name(body, url_path).unwrap_or_default();
    let family = classify_model_family(provider, &model_name);
    let tokenizer_type = select_tokenizer(provider, &model_name);

    TargetModel {
        provider,
        model_name,
        family,
        tokenizer_type,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_provider() {
        assert_eq!(detect_provider("api.openai.com"), Provider::OpenAI);
        assert_eq!(detect_provider("api.anthropic.com"), Provider::Anthropic);
        assert_eq!(
            detect_provider("generativelanguage.googleapis.com"),
            Provider::Google
        );
        assert_eq!(detect_provider("openrouter.ai"), Provider::OpenRouter);
        assert_eq!(detect_provider("api.deepseek.com"), Provider::DeepSeek);
        assert_eq!(detect_provider("random.example.com"), Provider::Unknown);
    }

    #[test]
    fn test_extract_model_from_body() {
        let body = serde_json::json!({"model": "gpt-4o", "messages": []});
        assert_eq!(extract_model_name(&body, "/v1/chat/completions"), Some("gpt-4o".into()));
    }

    #[test]
    fn test_extract_model_from_gemini_url() {
        let body = serde_json::json!({"contents": []});
        assert_eq!(
            extract_model_name(&body, "/v1beta/models/gemini-2.0-flash:generateContent"),
            Some("gemini-2.0-flash".into())
        );
    }

    #[test]
    fn test_classify_openai_reasoning() {
        assert_eq!(
            classify_model_family(Provider::OpenAI, "o3-mini"),
            ModelFamily::ReasoningOpenAI
        );
        assert_eq!(
            classify_model_family(Provider::OpenAI, "gpt-4o"),
            ModelFamily::GPT4
        );
    }

    #[test]
    fn test_classify_anthropic() {
        assert_eq!(
            classify_model_family(Provider::Anthropic, "claude-sonnet-4-20250514"),
            ModelFamily::Claude
        );
        assert_eq!(
            classify_model_family(Provider::Anthropic, "claude-haiku-3"),
            ModelFamily::ClaudeHaiku
        );
    }

    #[test]
    fn test_tokenizer_selection() {
        assert_eq!(
            select_tokenizer(Provider::OpenAI, "gpt-4o"),
            TokenizerType::O200kBase
        );
        assert_eq!(
            select_tokenizer(Provider::OpenAI, "gpt-4"),
            TokenizerType::Cl100kBase
        );
        assert_eq!(
            select_tokenizer(Provider::Anthropic, "claude-sonnet-4-20250514"),
            TokenizerType::Approximate
        );
    }
}
