
//! Stage 2b: Dynamic tool router.
//!
//! Classifies user intent from the last message and returns only
//! the relevant subset of tool definitions. Falls back to ALL tools
//! if intent is unclear (zero risk).

/// Tool category for routing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ToolCategory {
    FileSystem,
    Git,
    Search,
    Build,
    Network,
    Database,
    Other,
}

/// Classify the user's intent from their message.
pub fn classify_intent(message: &str) -> Option<ToolCategory> {
    let lower = message.to_lowercase();

    let mappings: &[(&[&str], ToolCategory)] = &[
        (&["file", "read", "write", "create", "delete", "rename", "move", "copy", "open", "save", "directory", "folder", "path"],
            ToolCategory::FileSystem),
        (&["git", "commit", "push", "pull", "branch", "merge", "rebase", "diff", "log", "stash", "checkout"],
            ToolCategory::Git),
        (&["search", "find", "grep", "look for", "where is", "locate"],
            ToolCategory::Search),
        (&["build", "compile", "cargo", "npm", "make", "test", "run", "execute", "install"],
            ToolCategory::Build),
        (&["http", "request", "api", "url", "fetch", "curl", "download", "upload"],
            ToolCategory::Network),
        (&["database", "sql", "query", "table", "insert", "select", "migrate"],
            ToolCategory::Database),
    ];

    for (keywords, category) in mappings {
        if keywords.iter().any(|kw| lower.contains(kw)) {
            return Some(category.clone());
        }
    }

    None // Unknown → return ALL tools (safe fallback)
}

/// Filter tool definitions by category. Returns indices of tools to keep.
pub fn filter_tools(
    tools: &[serde_json::Value],
    _category: &ToolCategory,
) -> Vec<usize> {
    // For now, return all tools — V2 will implement per-tool categorization
    // based on tool names and descriptions.
    (0..tools.len()).collect()
}

/// Select relevant tools based on user message.
/// Returns the filtered tools array, or the original if intent is unclear.
pub fn select_tools(
    tools: &[serde_json::Value],
    user_message: &str,
) -> Vec<serde_json::Value> {
    match classify_intent(user_message) {
        Some(category) => {
            let indices = filter_tools(tools, &category);
            indices.iter().map(|&i| tools[i].clone()).collect()
        }
        None => tools.to_vec(), // Safe fallback: return ALL tools
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_file_intent() {
        assert_eq!(classify_intent("Create a new file called main.rs"), Some(ToolCategory::FileSystem));
    }

    #[test]
    fn test_classify_git_intent() {
        assert_eq!(classify_intent("Commit my changes"), Some(ToolCategory::Git));
    }

    #[test]
    fn test_classify_unknown() {
        assert_eq!(classify_intent("What is the meaning of life?"), None);
    }
}
