use std::collections::HashMap;
use vapor_core::types::SectionKind;

/// Delta cache for cross-request deduplication.
///
/// Hashes each section independently. If a section's hash matches
/// the previous request, it's marked as cached and skips compression.
pub struct DeltaCache {
    hashes: HashMap<SectionKind, u64>,
}

impl DeltaCache {
    pub fn new() -> Self {
        Self { hashes: HashMap::new() }
    }

    /// Check if a section is unchanged from the previous request.
    pub fn is_cached(&self, kind: SectionKind, hash: u64) -> bool {
        self.hashes.get(&kind).is_some_and(|&prev| prev == hash)
    }

    /// Update the cache with a section's hash.
    pub fn update(&mut self, kind: SectionKind, hash: u64) {
        self.hashes.insert(kind, hash);
    }

    /// Mark sections as cached and return counts.
    pub fn check_sections(&mut self, sections: &mut [vapor_core::Section]) -> (usize, usize) {
        let mut hits = 0;
        let mut misses = 0;
        for section in sections.iter_mut() {
            if self.is_cached(section.kind, section.hash) {
                section.cached = true;
                hits += 1;
            } else {
                section.cached = false;
                self.update(section.kind, section.hash);
                misses += 1;
            }
        }
        (hits, misses)
    }
}

impl Default for DeltaCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vapor_core::types::Section;

    #[test]
    fn test_delta_cache() {
        let mut cache = DeltaCache::new();
        let mut sections = vec![
            Section::new(SectionKind::System, "You are helpful.".to_string()),
            Section::new(SectionKind::User, "Hello".to_string()),
        ];

        // First request: all misses
        let (hits, misses) = cache.check_sections(&mut sections);
        assert_eq!(hits, 0);
        assert_eq!(misses, 2);

        // Second request (same content): all hits
        let (hits, misses) = cache.check_sections(&mut sections);
        assert_eq!(hits, 2);
        assert_eq!(misses, 0);

        // Third request (user changed): system hits, user misses
        sections[1] = Section::new(SectionKind::User, "Goodbye".to_string());
        let (hits, misses) = cache.check_sections(&mut sections);
        assert_eq!(hits, 1);
        assert_eq!(misses, 1);
    }
}
