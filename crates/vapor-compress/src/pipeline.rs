use vapor_core::config::CompressConfig;
use vapor_core::types::Section;

use crate::delta::DeltaCache;
use crate::normalize;
use crate::structure;
use crate::compress;

/// Full Compress pipeline orchestrator.
///
/// Delta Cache → Normalize → Analyze → Compress → Budget
///
/// Any error in any stage → log and skip that stage.
pub struct CompressPipeline {
    config: CompressConfig,
    delta_cache: DeltaCache,
}

impl CompressPipeline {
    pub fn new(config: CompressConfig) -> Self {
        Self {
            config,
            delta_cache: DeltaCache::new(),
        }
    }

    /// Process all sections through the compression pipeline.
    pub fn process(&mut self, sections: &mut [Section]) -> PipelineResult {
        let mut result = PipelineResult::default();

        // Step 1: Delta cache check
        if self.config.delta_cache {
            let (hits, misses) = self.delta_cache.check_sections(sections);
            result.delta_hits = hits;
            result.delta_misses = misses;
        }

        // Step 2-4: Process non-cached sections
        for section in sections.iter_mut() {
            if section.cached { continue; }

            // Stage 1: Normalize
            if self.config.tier1 {
                section.content = normalize::normalize(&section.content);
            }

            // Stage 2: Structural analysis
            let profile = structure::detect_profile(&section.content);

            // Stage 3: Compress (Tier 1 rules + Tier 2 BNSI)
            if self.config.tier1 || self.config.tier2 {
                section.content = compress::compress(&section.content, profile);
            }

            // Recompute hash after modification
            section.rehash();
        }

        result
    }
}

#[derive(Debug, Default)]
pub struct PipelineResult {
    pub delta_hits: usize,
    pub delta_misses: usize,
    pub total_latency_us: u64,
}
