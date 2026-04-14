use vapor_core::types::{ModelFamily, TargetModel};

/// Apply per-model tuning to a compression prompt.
///
/// Different models respond to compression instructions differently.
/// This function adjusts the prompt based on the detected model family:
/// - Reasoning models: cap at L1 to protect thinking tokens
/// - Pro/flagship models: already concise, cap at L1
/// - Flash/Haiku models: respond well to compression, pass through
pub fn apply(base_prompt: &str, model: &TargetModel) -> String {
    match model.family() {
        // Reasoning models: cap at L1 to avoid wasting thinking tokens
        ModelFamily::ReasoningOpenAI | ModelFamily::ClaudeThinking | ModelFamily::DeepSeekR1 => {
            cap_to_l1(base_prompt)
        }

        // Pro/flagship models: already concise, L2+ has diminishing returns
        // Cap to L1 to avoid the overhead-without-savings problem
        ModelFamily::GeminiPro | ModelFamily::Claude => {
            cap_to_l1(base_prompt)
        }

        // Flash/Haiku: respond well to compression directives, pass through
        ModelFamily::GeminiFlash | ModelFamily::ClaudeHaiku => base_prompt.to_string(),

        // GPT-4 family: excellent compliance, pass through
        ModelFamily::GPT4 => base_prompt.to_string(),

        // DeepSeek-V3: excellent at L3, pass through
        ModelFamily::DeepSeekV3 => base_prompt.to_string(),

        // Other: pass through
        ModelFamily::Other => base_prompt.to_string(),
    }
}

/// Cap a prompt to L1 level.
///
/// If the prompt contains L2/L3-level instructions, replace with L1.
/// This prevents over-compression on models that are already concise.
fn cap_to_l1(prompt: &str) -> String {
    // If prompt is already L1 or shorter, pass through
    let l1 = include_str!("prompts/l1_trim.txt");
    if prompt == l1 || prompt.len() <= l1.len() {
        return prompt.to_string();
    }
    // Otherwise replace with L1
    l1.to_string()
}

