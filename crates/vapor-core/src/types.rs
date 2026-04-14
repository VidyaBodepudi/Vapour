use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════════════════════════════
//  Provider + Model
// ═══════════════════════════════════════════════════════════════════

/// LLM API provider, detected from the request URL host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Provider {
    OpenAI,
    Anthropic,
    Google,
    OpenRouter,
    DeepSeek,
    Unknown,
}

impl std::fmt::Display for Provider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OpenAI => write!(f, "openai"),
            Self::Anthropic => write!(f, "anthropic"),
            Self::Google => write!(f, "google"),
            Self::OpenRouter => write!(f, "openrouter"),
            Self::DeepSeek => write!(f, "deepseek"),
            Self::Unknown => write!(f, "unknown"),
        }
    }
}

/// Model family grouping for Vapor's per-model tuning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFamily {
    /// GPT-4o, GPT-4.1, etc.
    GPT4,
    /// o1, o3, o4-mini reasoning models
    ReasoningOpenAI,
    /// Claude Sonnet/Opus (non-thinking)
    Claude,
    /// Claude with extended thinking enabled
    ClaudeThinking,
    /// Haiku
    ClaudeHaiku,
    /// Gemini 2.5 Pro
    GeminiPro,
    /// Gemini 2.5 Flash
    GeminiFlash,
    /// DeepSeek-V3
    DeepSeekV3,
    /// DeepSeek-R1 reasoning
    DeepSeekR1,
    /// Qwen, GLM, Llama, Kimi, etc.
    Other,
}

/// Detected target model with provider and tokenizer info.
#[derive(Debug, Clone)]
pub struct TargetModel {
    pub provider: Provider,
    pub model_name: String,
    pub family: ModelFamily,
    pub tokenizer_type: TokenizerType,
}

impl TargetModel {
    pub fn family(&self) -> ModelFamily {
        self.family
    }

    /// Returns true if this is a reasoning model that should be capped at L1.
    pub fn is_reasoning_model(&self) -> bool {
        matches!(
            self.family,
            ModelFamily::ReasoningOpenAI | ModelFamily::ClaudeThinking | ModelFamily::DeepSeekR1
        )
    }
}

/// Tokenizer type to use for token counting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenizerType {
    /// OpenAI o200k_base (gpt-4o, o3, o4-mini)
    O200kBase,
    /// OpenAI cl100k_base (gpt-4, gpt-3.5-turbo)
    Cl100kBase,
    /// Approximate: 4 chars ≈ 1 token (fallback for non-OpenAI)
    Approximate,
}

// ═══════════════════════════════════════════════════════════════════
//  Request Sections
// ═══════════════════════════════════════════════════════════════════

/// Section kind within an LLM API request body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SectionKind {
    /// System prompt / developer message / system_instruction
    System,
    /// Tool/function definitions array
    Tools,
    /// Conversation history (all messages except the last user message)
    History,
    /// Last user message
    User,
}

impl std::fmt::Display for SectionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::System => write!(f, "system"),
            Self::Tools => write!(f, "tools"),
            Self::History => write!(f, "history"),
            Self::User => write!(f, "user"),
        }
    }
}

/// A parsed section of an LLM API request.
#[derive(Debug, Clone)]
pub struct Section {
    pub kind: SectionKind,
    pub content: String,
    /// xxh3 hash of the content, for delta cache comparisons.
    pub hash: u64,
    /// Whether this section was found unchanged in the delta cache.
    pub cached: bool,
}

impl Section {
    pub fn new(kind: SectionKind, content: String) -> Self {
        let hash = xxhash_rust::xxh3::xxh3_64(content.as_bytes());
        Self {
            kind,
            content,
            hash,
            cached: false,
        }
    }

    /// Recompute the hash after content modification.
    pub fn rehash(&mut self) {
        self.hash = xxhash_rust::xxh3::xxh3_64(self.content.as_bytes());
    }

    /// Approximate token count (4 chars ≈ 1 token).
    pub fn approx_tokens(&self) -> usize {
        self.content.len().div_ceil(4)
    }
}

// ═══════════════════════════════════════════════════════════════════
//  Compression Profiles (Compress)
// ═══════════════════════════════════════════════════════════════════

/// Domain-adaptive compression profile for Compress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionProfile {
    /// Preserve syntax, variable names; compress comments + prose
    Code,
    /// Preserve nouns, verbs, questions; compress filler
    Conversation,
    /// Preserve headings, key terms; compress connectors
    Documentation,
    /// Preserve structure, values; compress labels
    Data,
    /// Conservative — preserve chain-of-thought tokens
    Reasoning,
}

// ═══════════════════════════════════════════════════════════════════
//  Vapor Types
// ═══════════════════════════════════════════════════════════════════

/// Vapor compression level for output token reduction.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VaporLevel {
    /// No output compression
    Off,
    /// ~25-35% savings — safe for all tasks
    L1,
    /// ~40-55% savings — developer workflows
    L2,
    /// ~60-75% savings — maximum compression
    L3,
    /// ~35-50% savings — auto-detects task type, zero accuracy risk
    #[default]
    Adaptive,
}

impl std::fmt::Display for VaporLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Off => write!(f, "off"),
            Self::L1 => write!(f, "l1"),
            Self::L2 => write!(f, "l2"),
            Self::L3 => write!(f, "l3"),
            Self::Adaptive => write!(f, "adaptive"),
        }
    }
}

/// Detected task mode for Vapor's adaptive compression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskMode {
    /// Imperative actions: fix, refactor, add, deploy → compress aggressively
    Action,
    /// Questions, explanations, debugging → compress gently
    Reasoning,
    /// Write/draft/create polished content → no compression
    Creative,
}

// ═══════════════════════════════════════════════════════════════════
//  Metrics
// ═══════════════════════════════════════════════════════════════════

/// Combined metrics for a single request through the pipeline.
#[derive(Debug, Clone, Default)]
pub struct CompressionMetrics {
    pub provider: String,
    pub model: String,

    // Compression (input) metrics
    pub input_original_tokens: usize,
    pub input_compressed_tokens: usize,
    pub compress_latency_us: u64,
    pub delta_cache_hits: usize,
    pub delta_cache_misses: usize,
    pub per_stage_savings: StageSavings,

    // Vapor (request-side) metrics
    pub vapor_prompt_tokens_added: usize,
    pub vapor_latency_us: u64,
}

impl CompressionMetrics {
    pub fn input_ratio(&self) -> f64 {
        if self.input_compressed_tokens == 0 {
            return 1.0;
        }
        self.input_original_tokens as f64 / self.input_compressed_tokens as f64
    }
}

/// Per-stage token savings breakdown for Compress.
#[derive(Debug, Clone, Default)]
pub struct StageSavings {
    pub normalize: usize,
    pub structure: usize,
    pub compress: usize,
    pub tools: usize,
    pub context: usize,
    pub budget: usize,
}
