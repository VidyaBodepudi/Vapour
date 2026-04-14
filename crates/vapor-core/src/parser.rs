use crate::error::{TajError, TajResult};
use crate::types::{Provider, Section, SectionKind};

/// Parse a provider-specific request body into a `Vec<Section>`.
///
/// Each provider structures its API request differently. This parser
/// normalizes all of them into a uniform sequence of typed sections.
pub fn parse_request_body(provider: Provider, body: &serde_json::Value) -> TajResult<Vec<Section>> {
    match provider {
        Provider::Anthropic => parse_anthropic(body),
        Provider::OpenAI | Provider::DeepSeek | Provider::OpenRouter => parse_openai(body),
        Provider::Google => parse_gemini(body),
        Provider::Unknown => parse_openai(body), // best-effort fallback
    }
}

/// Reassemble parsed sections back into a provider-specific JSON body.
pub fn reassemble_body(
    provider: Provider,
    sections: &[Section],
    original_body: &serde_json::Value,
) -> TajResult<serde_json::Value> {
    match provider {
        Provider::Anthropic => reassemble_anthropic(sections, original_body),
        Provider::OpenAI | Provider::DeepSeek | Provider::OpenRouter => {
            reassemble_openai(sections, original_body)
        }
        Provider::Google => reassemble_gemini(sections, original_body),
        Provider::Unknown => reassemble_openai(sections, original_body),
    }
}

// ═══════════════════════════════════════════════════════════════════
//  Anthropic Parser
// ═══════════════════════════════════════════════════════════════════
//
// {
//   "model": "claude-sonnet-4-...",
//   "system": "..." | [{type: "text", text: "...", cache_control: {...}}],
//   "tools": [...],
//   "messages": [
//     {role: "user", content: "..."},
//     {role: "assistant", content: "..."},
//     ...
//     {role: "user", content: "..."} ← last user message
//   ]
// }

fn parse_anthropic(body: &serde_json::Value) -> TajResult<Vec<Section>> {
    let mut sections = Vec::new();

    // System prompt
    if let Some(system) = body.get("system") {
        let content = match system {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Array(blocks) => {
                // Array of content blocks — extract text
                blocks
                    .iter()
                    .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            _ => system.to_string(),
        };
        if !content.is_empty() {
            sections.push(Section::new(SectionKind::System, content));
        }
    }

    // Tools
    if let Some(tools) = body.get("tools").and_then(|t| t.as_array()) {
        if !tools.is_empty() {
            let content = serde_json::to_string(tools)
                .map_err(|e| TajError::BodyParse(format!("Failed to serialize tools: {}", e)))?;
            sections.push(Section::new(SectionKind::Tools, content));
        }
    }

    // Messages → History + User
    if let Some(messages) = body.get("messages").and_then(|m| m.as_array()) {
        if messages.len() > 1 {
            // All except last → History
            let history_msgs = &messages[..messages.len() - 1];
            let history_content = serde_json::to_string(history_msgs)
                .map_err(|e| TajError::BodyParse(format!("Failed to serialize history: {}", e)))?;
            sections.push(Section::new(SectionKind::History, history_content));
        }

        // Last message → User
        if let Some(last_msg) = messages.last() {
            let user_content = extract_message_text(last_msg);
            sections.push(Section::new(SectionKind::User, user_content));
        }
    }

    Ok(sections)
}

// ═══════════════════════════════════════════════════════════════════
//  OpenAI Parser (also DeepSeek, OpenRouter)
// ═══════════════════════════════════════════════════════════════════
//
// {
//   "model": "gpt-4o",
//   "messages": [
//     {role: "developer", content: "..."} ← system/developer message
//     {role: "user", content: "..."},
//     {role: "assistant", content: "..."},
//     ...
//     {role: "user", content: "..."} ← last user message
//   ],
//   "tools": [...]
// }

fn parse_openai(body: &serde_json::Value) -> TajResult<Vec<Section>> {
    let mut sections = Vec::new();

    if let Some(messages) = body.get("messages").and_then(|m| m.as_array()) {
        // Extract system/developer messages
        let system_msgs: Vec<_> = messages
            .iter()
            .filter(|m| {
                let role = m.get("role").and_then(|r| r.as_str()).unwrap_or("");
                role == "system" || role == "developer"
            })
            .collect();

        if !system_msgs.is_empty() {
            let content: Vec<String> = system_msgs
                .iter()
                .map(|m| extract_message_text(m))
                .collect();
            sections.push(Section::new(SectionKind::System, content.join("\n")));
        }

        // Non-system messages
        let non_system: Vec<_> = messages
            .iter()
            .filter(|m| {
                let role = m.get("role").and_then(|r| r.as_str()).unwrap_or("");
                role != "system" && role != "developer"
            })
            .collect();

        if non_system.len() > 1 {
            // History: all except last
            let history = &non_system[..non_system.len() - 1];
            let history_content = serde_json::to_string(history).map_err(|e| {
                TajError::BodyParse(format!("Failed to serialize history: {}", e))
            })?;
            sections.push(Section::new(SectionKind::History, history_content));
        }

        // Last non-system message → User
        if let Some(last) = non_system.last() {
            let user_content = extract_message_text(last);
            sections.push(Section::new(SectionKind::User, user_content));
        }
    }

    // Tools
    if let Some(tools) = body.get("tools").and_then(|t| t.as_array()) {
        if !tools.is_empty() {
            let content = serde_json::to_string(tools)
                .map_err(|e| TajError::BodyParse(format!("Failed to serialize tools: {}", e)))?;
            sections.push(Section::new(SectionKind::Tools, content));
        }
    }

    Ok(sections)
}

// ═══════════════════════════════════════════════════════════════════
//  Gemini Parser
// ═══════════════════════════════════════════════════════════════════
//
// {
//   "system_instruction": { "parts": [{ "text": "..." }] },
//   "tools": [...],
//   "contents": [
//     { "role": "user", "parts": [{ "text": "..." }] },
//     { "role": "model", "parts": [{ "text": "..." }] },
//     ...
//   ]
// }

fn parse_gemini(body: &serde_json::Value) -> TajResult<Vec<Section>> {
    let mut sections = Vec::new();

    // System instruction
    if let Some(sys_instr) = body.get("system_instruction") {
        let content = extract_gemini_parts(sys_instr);
        if !content.is_empty() {
            sections.push(Section::new(SectionKind::System, content));
        }
    }

    // Tools
    if let Some(tools) = body.get("tools").and_then(|t| t.as_array()) {
        if !tools.is_empty() {
            let content = serde_json::to_string(tools)
                .map_err(|e| TajError::BodyParse(format!("Failed to serialize tools: {}", e)))?;
            sections.push(Section::new(SectionKind::Tools, content));
        }
    }

    // Contents → History + User
    if let Some(contents) = body.get("contents").and_then(|c| c.as_array()) {
        if contents.len() > 1 {
            let history = &contents[..contents.len() - 1];
            let history_content = serde_json::to_string(history).map_err(|e| {
                TajError::BodyParse(format!("Failed to serialize history: {}", e))
            })?;
            sections.push(Section::new(SectionKind::History, history_content));
        }

        if let Some(last) = contents.last() {
            let user_content = extract_gemini_parts(last);
            sections.push(Section::new(SectionKind::User, user_content));
        }
    }

    Ok(sections)
}

// ═══════════════════════════════════════════════════════════════════
//  Reassembly
// ═══════════════════════════════════════════════════════════════════

fn reassemble_anthropic(
    sections: &[Section],
    original_body: &serde_json::Value,
) -> TajResult<serde_json::Value> {
    let mut body = original_body.clone();

    for section in sections {
        match section.kind {
            SectionKind::System => {
                // Preserve original format (string or array of blocks)
                if original_body
                    .get("system")
                    .is_some_and(|s| s.is_array())
                {
                    // Reconstruct as content block array
                    body["system"] = serde_json::json!([{
                        "type": "text",
                        "text": section.content
                    }]);
                } else {
                    body["system"] = serde_json::Value::String(section.content.clone());
                }
            }
            SectionKind::Tools => {
                let tools: serde_json::Value = serde_json::from_str(&section.content)
                    .unwrap_or_else(|_| original_body["tools"].clone());
                body["tools"] = tools;
            }
            SectionKind::History => {
                // Reconstruct messages array: history + user
                let history_msgs: Vec<serde_json::Value> =
                    serde_json::from_str(&section.content).unwrap_or_default();
                let user_section = sections.iter().find(|s| s.kind == SectionKind::User);

                let mut messages = history_msgs;
                if let Some(user) = user_section {
                    messages.push(serde_json::json!({
                        "role": "user",
                        "content": user.content
                    }));
                }
                body["messages"] = serde_json::Value::Array(messages);
            }
            SectionKind::User => {
                // Handled within History reassembly above, or standalone
                if sections.iter().all(|s| s.kind != SectionKind::History) {
                    body["messages"] = serde_json::json!([{
                        "role": "user",
                        "content": section.content
                    }]);
                }
            }
        }
    }

    Ok(body)
}

fn reassemble_openai(
    sections: &[Section],
    original_body: &serde_json::Value,
) -> TajResult<serde_json::Value> {
    let mut body = original_body.clone();
    let mut messages: Vec<serde_json::Value> = Vec::new();

    // System/developer message first
    if let Some(system) = sections.iter().find(|s| s.kind == SectionKind::System) {
        messages.push(serde_json::json!({
            "role": "developer",
            "content": system.content
        }));
    }

    // History
    if let Some(history) = sections.iter().find(|s| s.kind == SectionKind::History) {
        let history_msgs: Vec<serde_json::Value> =
            serde_json::from_str(&history.content).unwrap_or_default();
        messages.extend(history_msgs);
    }

    // User
    if let Some(user) = sections.iter().find(|s| s.kind == SectionKind::User) {
        messages.push(serde_json::json!({
            "role": "user",
            "content": user.content
        }));
    }

    body["messages"] = serde_json::Value::Array(messages);

    // Tools
    if let Some(tools_section) = sections.iter().find(|s| s.kind == SectionKind::Tools) {
        let tools: serde_json::Value = serde_json::from_str(&tools_section.content)
            .unwrap_or_else(|_| original_body["tools"].clone());
        body["tools"] = tools;
    }

    Ok(body)
}

fn reassemble_gemini(
    sections: &[Section],
    original_body: &serde_json::Value,
) -> TajResult<serde_json::Value> {
    let mut body = original_body.clone();

    for section in sections {
        match section.kind {
            SectionKind::System => {
                body["system_instruction"] = serde_json::json!({
                    "parts": [{ "text": section.content }]
                });
            }
            SectionKind::Tools => {
                let tools: serde_json::Value = serde_json::from_str(&section.content)
                    .unwrap_or_else(|_| original_body["tools"].clone());
                body["tools"] = tools;
            }
            SectionKind::History => {
                let history: Vec<serde_json::Value> =
                    serde_json::from_str(&section.content).unwrap_or_default();
                let user_section = sections.iter().find(|s| s.kind == SectionKind::User);

                let mut contents = history;
                if let Some(user) = user_section {
                    contents.push(serde_json::json!({
                        "role": "user",
                        "parts": [{ "text": user.content }]
                    }));
                }
                body["contents"] = serde_json::Value::Array(contents);
            }
            SectionKind::User => {
                if sections.iter().all(|s| s.kind != SectionKind::History) {
                    body["contents"] = serde_json::json!([{
                        "role": "user",
                        "parts": [{ "text": section.content }]
                    }]);
                }
            }
        }
    }

    Ok(body)
}

// ═══════════════════════════════════════════════════════════════════
//  Helpers
// ═══════════════════════════════════════════════════════════════════

/// Extract text content from a message object.
fn extract_message_text(msg: &serde_json::Value) -> String {
    // String content
    if let Some(text) = msg.get("content").and_then(|c| c.as_str()) {
        return text.to_string();
    }

    // Array of content blocks (Anthropic style)
    if let Some(blocks) = msg.get("content").and_then(|c| c.as_array()) {
        return blocks
            .iter()
            .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join("\n");
    }

    // Fallback
    msg.get("content")
        .map(|c| c.to_string())
        .unwrap_or_default()
}

/// Extract text from Gemini-style parts.
fn extract_gemini_parts(obj: &serde_json::Value) -> String {
    if let Some(parts) = obj.get("parts").and_then(|p| p.as_array()) {
        parts
            .iter()
            .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_anthropic() {
        let body = serde_json::json!({
            "model": "claude-sonnet-4-20250514",
            "system": "You are a helpful assistant.",
            "messages": [
                {"role": "user", "content": "Hello"},
                {"role": "assistant", "content": "Hi there!"},
                {"role": "user", "content": "What is Rust?"}
            ]
        });

        let sections = parse_anthropic(&body).unwrap();
        assert_eq!(sections.len(), 3); // system, history, user
        assert_eq!(sections[0].kind, SectionKind::System);
        assert_eq!(sections[0].content, "You are a helpful assistant.");
        assert_eq!(sections[1].kind, SectionKind::History);
        assert_eq!(sections[2].kind, SectionKind::User);
        assert_eq!(sections[2].content, "What is Rust?");
    }

    #[test]
    fn test_parse_openai() {
        let body = serde_json::json!({
            "model": "gpt-4o",
            "messages": [
                {"role": "developer", "content": "Be concise."},
                {"role": "user", "content": "Hello"},
                {"role": "assistant", "content": "Hi!"},
                {"role": "user", "content": "Explain Rust."}
            ]
        });

        let sections = parse_openai(&body).unwrap();
        assert!(sections.iter().any(|s| s.kind == SectionKind::System));
        assert!(sections.iter().any(|s| s.kind == SectionKind::User));
        let user = sections.iter().find(|s| s.kind == SectionKind::User).unwrap();
        assert_eq!(user.content, "Explain Rust.");
    }

    #[test]
    fn test_parse_gemini() {
        let body = serde_json::json!({
            "system_instruction": {
                "parts": [{"text": "You are a coding assistant."}]
            },
            "contents": [
                {"role": "user", "parts": [{"text": "Hello"}]},
                {"role": "model", "parts": [{"text": "Hi!"}]},
                {"role": "user", "parts": [{"text": "What is Rust?"}]}
            ]
        });

        let sections = parse_gemini(&body).unwrap();
        assert_eq!(sections[0].kind, SectionKind::System);
        assert_eq!(sections[0].content, "You are a coding assistant.");
        let user = sections.iter().find(|s| s.kind == SectionKind::User).unwrap();
        assert_eq!(user.content, "What is Rust?");
    }
}
