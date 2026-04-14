use crate::error::TajResult;
use crate::types::CompressionMetrics;
use rusqlite::Connection;
use std::path::Path;

/// Metrics store backed by SQLite.
pub struct MetricsStore {
    conn: Connection,
}

impl MetricsStore {
    /// Open or create the metrics database.
    pub fn open(path: &Path) -> TajResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    /// Open an in-memory database (for testing).
    pub fn open_in_memory() -> TajResult<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    fn init_schema(&self) -> TajResult<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS compressions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL DEFAULT (datetime('now')),
                provider TEXT NOT NULL,
                model TEXT,
                input_original INTEGER NOT NULL,
                input_compressed INTEGER NOT NULL,
                input_ratio REAL NOT NULL,
                compress_latency_us INTEGER NOT NULL,
                vapor_prompt_added INTEGER DEFAULT 0,
                vapor_latency_us INTEGER DEFAULT 0,
                delta_cache_hits INTEGER DEFAULT 0,
                delta_cache_misses INTEGER DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_timestamp ON compressions(timestamp);"
        )?;
        Ok(())
    }

    /// Record metrics for a single request.
    pub fn record(&self, m: &CompressionMetrics) -> TajResult<()> {
        self.conn.execute(
            "INSERT INTO compressions (
                provider, model, input_original, input_compressed, input_ratio,
                compress_latency_us, vapor_prompt_added, vapor_latency_us,
                delta_cache_hits, delta_cache_misses
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            rusqlite::params![
                m.provider,
                m.model,
                m.input_original_tokens,
                m.input_compressed_tokens,
                m.input_ratio(),
                m.compress_latency_us,
                m.vapor_prompt_tokens_added,
                m.vapor_latency_us,
                m.delta_cache_hits,
                m.delta_cache_misses,
            ],
        )?;
        Ok(())
    }

    /// Get total request count.
    pub fn total_requests(&self) -> TajResult<usize> {
        let count: usize = self.conn.query_row(
            "SELECT COUNT(*) FROM compressions", [], |row| row.get(0),
        )?;
        Ok(count)
    }

    /// Get total input tokens saved.
    pub fn total_input_saved(&self) -> TajResult<usize> {
        let saved: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(input_original - input_compressed), 0) FROM compressions",
            [], |row| row.get(0),
        )?;
        Ok(saved.max(0) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_and_query() {
        let store = MetricsStore::open_in_memory().unwrap();
        let m = CompressionMetrics {
            provider: "openai".to_string(),
            model: "gpt-4o".to_string(),
            input_original_tokens: 1000,
            input_compressed_tokens: 700,
            compress_latency_us: 5000,
            ..Default::default()
        };
        store.record(&m).unwrap();
        assert_eq!(store.total_requests().unwrap(), 1);
        assert_eq!(store.total_input_saved().unwrap(), 300);
    }
}
