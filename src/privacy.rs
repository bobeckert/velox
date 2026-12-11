//! Basic privacy / ad-blocking layer (Step 4 foundation)
//!
//! A simple request filter that can be hooked into CEF's RequestHandler.
//! Loads a small built-in blocklist and can be extended with EasyList later.

use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct BlockRule {
    pub pattern: String,
    pub is_domain: bool,
}

pub struct AdBlocker {
    domains: HashSet<String>,
    patterns: Vec<String>,
}

impl AdBlocker {
    pub fn new() -> Self {
        let mut blocker = Self {
            domains: HashSet::new(),
            patterns: Vec::new(),
        };
        // Built-in starter list (expand with EasyList / EasyPrivacy later)
        blocker.add_domain("doubleclick.net");
        blocker.add_domain("googlesyndication.com");
        blocker.add_domain("googleadservices.com");
        blocker.add_domain("adservice.google.com");
        blocker.add_domain("facebook.net");
        blocker.add_domain("scorecardresearch.com");
        blocker
    }

    pub fn add_domain(&mut self, domain: &str) {
        self.domains.insert(domain.to_lowercase());
    }

    pub fn add_pattern(&mut self, pattern: &str) {
        self.patterns.push(pattern.to_lowercase());
    }

    /// Returns true if the URL should be blocked.
    pub fn should_block(&self, url: &str) -> bool {
        let lower = url.to_lowercase();
        // Domain match
        for domain in &self.domains {
            if lower.contains(domain) {
                return true;
            }
        }
        // Simple substring patterns
        for pattern in &self.patterns {
            if lower.contains(pattern) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known_ad_domains() {
        let blocker = AdBlocker::new();
        assert!(blocker.should_block("https://doubleclick.net/ad"));
        assert!(blocker.should_block("https://www.googleadservices.com/pagead"));
        assert!(!blocker.should_block("https://example.com"));
    }
}
