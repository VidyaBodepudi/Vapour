use vapor_core::types::{Provider, TargetModel};
use vapor_core::config::VaporConfig;

/// Inject API-level parameters for output compression.
///
/// Mutates the request body to add stop_sequences, max_tokens,
/// and frequency_penalty based on the provider and config.
pub fn inject_api_params(
    body: &mut serde_json::Value,
    model: &TargetModel,
    config: &VaporConfig,
) {
    if !config.enabled {
        return;
    }

    // Stop sequences to cut postscript
    if config.inject_stop_sequences {
        inject_stop_sequences(body, model.provider);
    }

    // Frequency penalty for repetition reduction (OpenAI/DeepSeek only)
    if config.inject_frequency_penalty
        && matches!(model.provider, Provider::OpenAI | Provider::DeepSeek)
        && body.get("frequency_penalty").is_none()
    {
        body["frequency_penalty"] = serde_json::json!(0.3);
    }
}

fn inject_stop_sequences(body: &mut serde_json::Value, provider: Provider) {
    let stops: Vec<&str> = match provider {
        Provider::OpenAI | Provider::DeepSeek | Provider::OpenRouter => {
            vec!["\n\nIs there", "\n\nLet me know", "\n\nI hope", "\n\nFeel free"]
        }
        Provider::Anthropic => {
            vec!["Is there anything", "Let me know", "I hope this"]
        }
        _ => return,
    };

    let field = match provider {
        Provider::Anthropic => "stop_sequences",
        _ => "stop",
    };

    // Don't overwrite user-provided stop sequences
    if body.get(field).is_some() {
        return;
    }

    body[field] = serde_json::json!(stops);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inject_stop_sequences_openai() {
        let config = VaporConfig {
            enabled: true,
            inject_stop_sequences: true,
            ..Default::default()
        };
        let model = TargetModel {
            provider: Provider::OpenAI,
            model_name: "gpt-4o".to_string(),
            family: vapor_core::types::ModelFamily::GPT4,
            tokenizer_type: vapor_core::types::TokenizerType::O200kBase,
        };
        let mut body = serde_json::json!({"model": "gpt-4o", "messages": []});

        inject_api_params(&mut body, &model, &config);

        assert!(body.get("stop").is_some());
    }

    #[test]
    fn test_no_overwrite_existing_stops() {
        let config = VaporConfig {
            enabled: true,
            inject_stop_sequences: true,
            ..Default::default()
        };
        let model = TargetModel {
            provider: Provider::OpenAI,
            model_name: "gpt-4o".to_string(),
            family: vapor_core::types::ModelFamily::GPT4,
            tokenizer_type: vapor_core::types::TokenizerType::O200kBase,
        };
        let mut body = serde_json::json!({"model": "gpt-4o", "stop": ["custom"]});

        inject_api_params(&mut body, &model, &config);

        // Should preserve user's custom stop sequence
        assert_eq!(body["stop"], serde_json::json!(["custom"]));
    }
}
