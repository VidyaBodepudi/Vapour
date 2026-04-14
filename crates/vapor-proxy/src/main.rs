mod forward;
mod handlers;
mod middleware;

use clap::{Parser, Subcommand};
use anyhow::Result;
use tracing_subscriber::EnvFilter;

use vapor_core::config::Config;

#[derive(Parser)]
#[command(name = "vapor", about = "Vapor — Unidirectional LLM token compression proxy")]
#[command(version, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the HTTP proxy (default)
    Serve,

    /// Manage configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// Show compression statistics
    Stats {
        /// Time range (e.g., "7d", "24h", "30d")
        #[arg(long, default_value = "7d")]
        last: String,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Show current configuration
    Show,
    /// Set a configuration value
    Set {
        /// Config key (e.g., "vapor.level")
        key: String,
        /// Config value (e.g., "l2")
        value: String,
    },
    /// Create default config file
    Init,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        None | Some(Commands::Serve) => {
            serve().await
        }

        Some(Commands::Config { action }) => {
            handle_config(action)
        }

        Some(Commands::Stats { last }) => {
            handle_stats(&last)
        }
    }
}

async fn serve() -> Result<()> {
    let config = Config::load_default()?;

    println!();
    println!("  ╔══════════════════════════════════════════╗");
    println!("  ║        Vapor Compression Runtime          ║");
    println!("  ╚══════════════════════════════════════════╝");
    println!();
    println!("  Compress (input):   {}",
        if config.compress.enabled { "✅ ON" } else { "❌ OFF" });
    println!("  Prompt (output):    {} (level: {})",
        if config.vapor.enabled { "✅ ON" } else { "❌ OFF" },
        config.vapor.level);
    println!();
    println!("  Listening on:       http://{}", config.proxy.listen);
    println!();
    println!("  Configure your client:");
    println!("    export HTTP_PROXY=http://{}", config.proxy.listen);
    println!("    export HTTPS_PROXY=http://{}", config.proxy.listen);
    println!();
    println!("  Or configure per-tool:");
    println!("    vapor config set vapor.level l2");
    println!("    vapor config set compress.enabled false");
    println!();

    let listen_addr = config.proxy.listen.clone();

    let app = middleware::build_router(config);

    let listener = tokio::net::TcpListener::bind(&listen_addr).await?;
    tracing::info!("Proxy server started on {}", listen_addr);

    axum::serve(listener, app).await?;

    Ok(())
}

fn handle_config(action: ConfigAction) -> Result<()> {
    match action {
        ConfigAction::Show => {
            let config = Config::load_default()?;
            let toml_str = toml::to_string_pretty(&config)?;
            println!("{}", toml_str);
        }
        ConfigAction::Set { key, value } => {
            let config_path = Config::default_path()?;
            let mut config = Config::load_default()?;
            config.set_value(&key, &value)?;
            config.save(&config_path)?;
            println!("✅ Set {} = {}", key, value);
        }
        ConfigAction::Init => {
            let config_path = Config::default_path()?;
            if config_path.exists() {
                println!("Config already exists at {}", config_path.display());
            } else {
                let config = Config::default();
                config.save(&config_path)?;
                println!("✅ Created default config at {}", config_path.display());
            }
        }
    }
    Ok(())
}

fn handle_stats(last: &str) -> Result<()> {
    println!("📊 Compression stats for last {}:", last);
    println!();

    // Try to open the metrics DB
    let data_dir = Config::data_dir()?;
    let db_path = data_dir.join("metrics.db");

    if !db_path.exists() {
        println!("  No data yet — start the proxy with `vapor serve` first.");
        return Ok(());
    }

    let store = vapor_core::metrics::MetricsStore::open(&db_path)?;
    let total = store.total_requests()?;
    let saved = store.total_input_saved()?;

    println!("  Total requests:     {}", total);
    println!("  Input tokens saved: {}", saved);

    Ok(())
}
