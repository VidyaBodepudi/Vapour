/// Living_Context.md document structure.

#[derive(Debug, Clone, Default)]
pub struct LiveContextDocument {
    pub active_task: String,
    pub decisions: Vec<ContextEntry>,
    pub facts: Vec<ContextEntry>,
    pub preferences: Vec<ContextEntry>,
    pub recent_turns: Vec<TurnSummary>,
}

#[derive(Debug, Clone)]
pub struct ContextEntry {
    pub timestamp: String,
    pub content: String,
    pub relevance_score: f64,
}

#[derive(Debug, Clone)]
pub struct TurnSummary {
    pub turn_number: usize,
    pub summary: String,
}
