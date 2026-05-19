# Vapor ⚡

**LLM input token compression runtime** — reduce the tokens you send to any LLM via a transparent HTTP proxy.

Vapor sits between your client and the LLM API. Every request passes through a multi-stage compression pipeline that strips waste, deduplicates content, and injects format instructions — directly reducing your billed token count.

# PLEASE NOTE. I learned through this, that this approach actually doesn't solve the token budget. it just helps reduce the visible output but the models have already generated the full output, and Vapour just shrinks the received text. It was a fun learning projet though

| Mechanism | How It Works | Savings |
|:----------|:-------------|:--------|
| **Extractive Compression** | Filler removal, dedup, delta caching, tool routing | 15-40% input |
| **Prompt Injection** | System prompt prepend → model generates fewer output tokens | 25-75% output |
| **API Parameter Mutation** | `stop_sequences`, `frequency_penalty` → cut generation waste | 10-20% output |

## Quick Start

```bash
# Build from source
cargo build --release

# Initialize config
vapor config init

# Start the proxy
vapor serve
```

```
  ╔══════════════════════════════════════════╗
  ║        Vapor Compression Runtime         ║
  ╚══════════════════════════════════════════╝

  Compression: ✅ ON
  Prompting:   ✅ ON (level: adaptive)

  Listening on: http://127.0.0.1:8080
```

Point your LLM client at the proxy:

```bash
export HTTP_PROXY=http://127.0.0.1:8080
export HTTPS_PROXY=http://127.0.0.1:8080
```

That's it. Every API call now goes through Vapor automatically.

## Configuration

Configure from your IDE terminal:

```bash
# Set compression level
vapor config set vapor.level l2

# Disable input compression
vapor config set compress.enabled false

# Enable frequency penalty injection
vapor config set vapor.inject_frequency_penalty true

# Show current config
vapor config show

# View compression stats
vapor stats
```

Or edit `~/.vapor/config.toml` directly. See [`config.example.toml`](config.example.toml) for all options.

### Compression Levels

| Level | Savings | Use Case |
|:------|:--------|:---------|
| `off` | 0% | Disabled |
| `l1` | 25-35% | Safe for all tasks — strips filler and formatting waste |
| `l2` | 40-55% | Developer workflows — shorthand, bullets, tables |
| `l3` | 60-75% | Maximum compression — telegraphic, symbolic operators |
| `adaptive` | 35-50% | **Default.** Auto-detects: Action→L2, Reasoning→L1, Creative→off |

## How It Works

```
┌──────────┐     ┌──────────────────────────────────┐     ┌──────────┐
│  Client  │────▶│          Vapor Proxy              │────▶│ LLM API  │
│ (IDE/CLI)│     │                                    │     │(Provider)│
│          │     │  ┌───────────┐  ┌──────────────┐  │     │          │
│          │     │  │ COMPRESS  │  │   INJECT     │  │     │          │
│          │     │  │           │→ │              │  │     │          │
│          │     │  │ •Dedup    │  │ •Sys prompt  │  │     │          │
│          │     │  │ •Filler   │  │ •stop_seqs   │  │     │          │
│          │     │  │ •Delta    │  │ •freq_pen    │  │     │          │
│          │     │  └───────────┘  └──────────────┘  │     │          │
│          │◀────│                                    │◀────│          │
└──────────┘     └──────────────────────────────────┘     └──────────┘
```

### Compress Pipeline (Input Reduction)

1. **Delta Cache** — Hash each section. Skip unchanged sections across requests.
2. **Normalize** — Remove filler phrases, model greetings, collapse whitespace.
3. **Structural Analysis** — Detect content type and select compression profile.
4. **Tier 1 Rules** — Boilerplate removal, stop word filtering, deduplication.
5. **Tier 2 BNSI** — N-gram self-information scoring (coming soon).

### Prompt Injection (Output Reduction)

1. **System Prompt Injection** — Prepend compression instructions. The LLM follows format rules and generates fewer tokens.
2. **Adaptive Mode Detection** — Classify as Action/Reasoning/Creative and select the right level (zero accuracy risk).
3. **API Parameter Mutation** — Inject `stop_sequences` to cut postscript, `frequency_penalty` to reduce repetition.
4. **Per-Model Tuning** — Cap reasoning models (o3, Claude Thinking, DeepSeek-R1) to L1.

All mechanisms are **request-side only** — they directly reduce what you're billed for.

## Supported Providers

| Provider | Detection | Parsing | Tested |
|:---------|:----------|:--------|:-------|
| OpenAI | ✅ | ✅ | ✅ |
| Anthropic | ✅ | ✅ | ✅ |
| Google Gemini | ✅ | ✅ | ✅ |
| DeepSeek | ✅ | ✅ | — |
| OpenRouter | ✅ | ✅ | — |

## Architecture

```
Vapor/
├── Cargo.toml              # Workspace manifest
├── crates/
│   ├── vapor-core/         # Shared types, config, detection, parser, tokenizer, metrics
│   ├── vapor-compress/     # Input compression pipeline
│   ├── vapor-context/      # Living_Context.md manager
│   ├── vapor-prompt/       # Prompt injection, mode detection, API params
│   ├── vapor-proxy/        # HTTP proxy binary (`vapor`)
│   └── vapor-bench/        # Benchmark harness
├── config.example.toml
├── LICENSE                 # Apache 2.0
└── README.md
```

## Safety

Vapor is **fail-safe by design**. If any stage errors:

1. Error is logged
2. Original request is forwarded **unmodified**
3. No request is ever blocked or broken

## License

Apache 2.0 — see [LICENSE](LICENSE).
