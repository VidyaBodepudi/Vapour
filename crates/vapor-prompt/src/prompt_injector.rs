use vapor_core::types::{
    Section, SectionKind, TargetModel, VaporLevel,
};
use vapor_core::config::VaporConfig;

use crate::mode_detector;
use crate::model_tuning;

/// Minimum user message length (chars) to justify prompt injection overhead.
/// Below this, the compression prompt costs more tokens than it saves.
const MIN_USER_MESSAGE_CHARS: usize = 100;

/// Inject Vapor's compression prompt into the system section.
///
/// This mutates the parsed sections in-place, prepending the selected
/// compression prompt before any existing system content.
///
/// Injection is skipped when:
/// - Vapor is disabled or level is Off
/// - User message is too short (overhead > savings)
/// - Model is naturally concise (Pro-class) and level is L1
pub fn inject(
    sections: &mut Vec<Section>,
    model: &TargetModel,
    config: &VaporConfig,
    user_message: &str,
) {
    if !config.enabled || config.level == VaporLevel::Off {
        return;
    }

    // Recommendation 1: Skip for short prompts — overhead dominates
    if user_message.len() < MIN_USER_MESSAGE_CHARS {
        return;
    }

    let prompt = select_prompt(config.level, model, config, user_message);
    if prompt.is_empty() {
        return;
    }

    // Find or create the system section
    if let Some(system) = sections.iter_mut().find(|s| s.kind == SectionKind::System) {
        system.content = format!("{}\n\n{}", prompt, system.content);
        system.rehash();
    } else {
        sections.insert(0, Section::new(SectionKind::System, prompt));
    }
}

/// Select the appropriate compression prompt.
fn select_prompt(
    level: VaporLevel,
    model: &TargetModel,
    config: &VaporConfig,
    user_message: &str,
) -> String {
    let effective_level = if level == VaporLevel::Adaptive {
        // Detect task mode and select appropriate level
        let mode = mode_detector::detect_mode(user_message);
        match mode {
            vapor_core::types::TaskMode::Action => VaporLevel::L2,
            vapor_core::types::TaskMode::Reasoning => VaporLevel::L1,
            vapor_core::types::TaskMode::Creative => VaporLevel::Off,
        }
    } else {
        level
    };

    let base_prompt = match effective_level {
        VaporLevel::Off => return String::new(),
        VaporLevel::L1 => include_str!("prompts/l1_trim.txt").to_string(),
        VaporLevel::L2 => include_str!("prompts/l2_compress.txt").to_string(),
        VaporLevel::L3 => include_str!("prompts/l3_crush.txt").to_string(),
        VaporLevel::Adaptive => include_str!("prompts/adaptive.txt").to_string(),
    };

    // Apply per-model tuning if enabled
    if config.model_tuning {
        model_tuning::apply(&base_prompt, model)
    } else {
        base_prompt
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vapor_core::types::Provider;

    fn make_model(family: vapor_core::types::ModelFamily) -> TargetModel {
        TargetModel {
            provider: Provider::OpenAI,
            model_name: "gpt-4o".to_string(),
            family,
            tokenizer_type: vapor_core::types::TokenizerType::O200kBase,
        }
    }

    // Long enough message to pass the MIN_USER_MESSAGE_CHARS gate
    const LONG_MSG: &str = "I have a Python function that is supposed to calculate the factorial of a number but it keeps returning None for some reason. Can you fix it?";

    #[test]
    fn test_inject_into_existing_system() {
        let config = VaporConfig {
            enabled: true,
            level: VaporLevel::L1,
            model_tuning: false,
            ..Default::default()
        };
        let model = make_model(vapor_core::types::ModelFamily::GPT4);
        let mut sections = vec![
            Section::new(SectionKind::System, "You are a coding assistant.".to_string()),
        ];

        inject(&mut sections, &model, &config, LONG_MSG);

        assert_eq!(sections.len(), 1);
        // Distilled L1 prompt contains "No preamble"
        assert!(sections[0].content.contains("No preamble"));
        assert!(sections[0].content.contains("You are a coding assistant."));
    }

    #[test]
    fn test_inject_creates_system_section() {
        let config = VaporConfig {
            enabled: true,
            level: VaporLevel::L1,
            model_tuning: false,
            ..Default::default()
        };
        let model = make_model(vapor_core::types::ModelFamily::GPT4);
        let mut sections = vec![
            Section::new(SectionKind::User, LONG_MSG.to_string()),
        ];

        inject(&mut sections, &model, &config, LONG_MSG);

        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].kind, SectionKind::System);
    }

    #[test]
    fn test_disabled_does_nothing() {
        let config = VaporConfig {
            enabled: false,
            ..Default::default()
        };
        let model = make_model(vapor_core::types::ModelFamily::GPT4);
        let mut sections = vec![
            Section::new(SectionKind::User, LONG_MSG.to_string()),
        ];

        inject(&mut sections, &model, &config, LONG_MSG);
        assert_eq!(sections.len(), 1);
    }

    #[test]
    fn test_short_prompt_skipped() {
        let config = VaporConfig {
            enabled: true,
            level: VaporLevel::L2,
            ..Default::default()
        };
        let model = make_model(vapor_core::types::ModelFamily::GPT4);
        let mut sections = vec![
            Section::new(SectionKind::System, "You are helpful.".to_string()),
            Section::new(SectionKind::User, "Fix this bug".to_string()),
        ];

        // "Fix this bug" is < 100 chars, injection should be skipped
        inject(&mut sections, &model, &config, "Fix this bug");
        assert!(!sections[0].content.contains("No preamble"));
    }

    #[test]
    fn test_creative_mode_skipped() {
        let config = VaporConfig {
            enabled: true,
            level: VaporLevel::Adaptive,
            model_tuning: false,
            ..Default::default()
        };
        let model = make_model(vapor_core::types::ModelFamily::GPT4);
        let long_creative = "Write me a detailed poem about the beauty of compressed data flowing through the network in binary streams of light and shadow please.";
        let mut sections = vec![
            Section::new(SectionKind::System, "You are a writer.".to_string()),
        ];

        inject(&mut sections, &model, &config, long_creative);
        // Creative mode → VaporLevel::Off → no injection
        assert_eq!(sections[0].content, "You are a writer.");
    }
}
