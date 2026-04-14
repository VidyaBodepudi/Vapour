use vapor_core::types::TaskMode;

/// Detect the task mode from the user's message for adaptive compression.
///
/// Priority:
/// 1. Explicit user overrides ("be brief", "explain in detail")
/// 2. Action signals (imperative verbs + code/file targets)
/// 3. Reasoning signals (question words)
/// 4. Creative signals ("write me", "draft")
/// 5. Default: Reasoning (safer to explain than under-explain)
pub fn detect_mode(user_message: &str) -> TaskMode {
    let lower = user_message.to_lowercase();
    let trimmed = lower.trim();

    // Priority 1: Explicit overrides (use specific phrases to avoid false positives
    // like "compressed data" matching "compress")
    if contains_any(&lower, &["be brief", "be terse", "compress output", "short answer"]) {
        return TaskMode::Action;
    }
    if contains_any(&lower, &["explain in detail", "elaborate", "walk me through", "in depth"]) {
        return TaskMode::Reasoning;
    }

    // Priority 2: Creative signals (checked BEFORE action to prevent
    // "write a poem" from matching the "write" action verb)
    if contains_any(&lower, &[
        "write me", "write a poem", "write a story", "write a song",
        "write a letter", "write a essay", "write an essay",
        "draft", "compose", "poem", "story",
        "create a doc", "create a report",
    ]) {
        return TaskMode::Creative;
    }

    // Priority 3: Action signals
    let action_verbs = [
        "fix", "refactor", "add", "remove", "install", "run", "deploy",
        "update", "delete", "rename", "move", "create", "build", "test",
        "start", "stop", "restart", "configure", "set", "change",
    ];
    if action_verbs.iter().any(|v| trimmed.starts_with(v)) {
        return TaskMode::Action;
    }

    // Priority 4: Reasoning signals
    let question_words = ["what", "why", "how", "when", "should", "would", "could", "can", "is", "are"];
    if question_words.iter().any(|q| trimmed.starts_with(q)) {
        return TaskMode::Reasoning;
    }

    // Priority 5: Mirror — if message is very short (< 6 words), likely action
    if trimmed.split_whitespace().count() < 6 {
        return TaskMode::Action;
    }

    // Default: Reasoning (safer)
    TaskMode::Reasoning
}

fn contains_any(text: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|p| text.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_action_detection() {
        assert_eq!(detect_mode("fix the compile error in main.rs"), TaskMode::Action);
        assert_eq!(detect_mode("refactor this function"), TaskMode::Action);
        assert_eq!(detect_mode("add a new endpoint"), TaskMode::Action);
    }

    #[test]
    fn test_reasoning_detection() {
        assert_eq!(detect_mode("why does Rust use ownership?"), TaskMode::Reasoning);
        assert_eq!(detect_mode("how does the borrow checker work?"), TaskMode::Reasoning);
        assert_eq!(detect_mode("what is the difference between &str and String?"), TaskMode::Reasoning);
    }

    #[test]
    fn test_creative_detection() {
        assert_eq!(detect_mode("write me a README for this project"), TaskMode::Creative);
        assert_eq!(detect_mode("draft an email to the team"), TaskMode::Creative);
    }

    #[test]
    fn test_explicit_override() {
        assert_eq!(detect_mode("explain in detail how lifetimes work"), TaskMode::Reasoning);
        assert_eq!(detect_mode("be brief: what is Rust?"), TaskMode::Action);
    }

    #[test]
    fn test_short_message_defaults_action() {
        assert_eq!(detect_mode("cargo build"), TaskMode::Action);
    }
}
