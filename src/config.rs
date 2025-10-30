use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawlerConfig {
    pub max_pages: usize,
    pub max_depth: u32,
    pub timeout_seconds: u64,
    pub user_agent: String,
    pub respect_robots_txt: bool,
    pub delay_ms: u64,
    pub workers: usize,
}

impl Default for CrawlerConfig {
    fn default() -> Self {
        CrawlerConfig {
            max_pages: 100,
            max_depth: 3,
            timeout_seconds: 10,
            user_agent: "RustCrawler-Pro/2.0".to_string(),
            respect_robots_txt: true,
            delay_ms: 500,
            workers: 4,
        }
    }
}