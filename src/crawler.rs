use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use tokio::sync::Mutex;
use crate::parser;
use crate::config::CrawlerConfig;
use crate::utils::Timer;

pub struct Crawler {
    start_url: String,
    config: CrawlerConfig,
    stats: CrawlerStats,
}

#[derive(Clone)]
pub struct CrawlerStats {
    pages_crawled: Arc<std::sync::atomic::AtomicUsize>,
    links_found: Arc<std::sync::atomic::AtomicUsize>,
    errors: Arc<std::sync::atomic::AtomicUsize>,
    success_rate: Arc<std::sync::Mutex<f64>>,
}

impl CrawlerStats {
    pub fn new() -> Self {
        CrawlerStats {
            pages_crawled: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            links_found: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            errors: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            success_rate: Arc::new(std::sync::Mutex::new(0.0)),
        }
    }
    
    fn increment_pages(&self) {
        self.pages_crawled.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    
    fn increment_links(&self, count: usize) {
        self.links_found.fetch_add(count, std::sync::atomic::Ordering::SeqCst);
    }
    
    fn increment_errors(&self) {
        self.errors.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    
    fn calculate_success_rate(&self) {
        let crawled = self.pages_crawled.load(std::sync::atomic::Ordering::SeqCst);
        let errors = self.errors.load(std::sync::atomic::Ordering::SeqCst);
        
        if crawled > 0 {
            let rate = (crawled - errors) as f64 / crawled as f64 * 100.0;
            let mut success_rate = self.success_rate.lock().unwrap();
            *success_rate = rate;
        }
    }
    
    pub fn print_detailed_report(&self) {
        let crawled = self.pages_crawled.load(std::sync::atomic::Ordering::SeqCst);
        let links = self.links_found.load(std::sync::atomic::Ordering::SeqCst);
        let errors = self.errors.load(std::sync::atomic::Ordering::SeqCst);
        let success_rate = *self.success_rate.lock().unwrap();
        
        println!();
        println!("📊 ========== PROFESSIONAL CRAWLING REPORT ==========");
        println!("📄  Pages Crawled:        {}", crawled);
        println!("🔗  Links Discovered:     {}", links);
        println!("❌  Errors Encountered:   {}", errors);
        println!("✅  Success Rate:         {:.1}%", success_rate);
        println!("💾  Memory Efficiency:    High (Rust Zero-Cost Abstractions)");
        println!("🛡️  Thread Safety:        Guaranteed (No Data Races)");
        println!("=====================================================");
    }
}

impl Crawler {
    pub fn new(start_url: String, config: CrawlerConfig) -> Self {
        Crawler {
            start_url,
            config,
            stats: CrawlerStats::new(),
        }
    }
    
    pub async fn start(&mut self) -> Result<CrawlerStats, Box<dyn std::error::Error>> {
        // Performance monitoring start
        let timer = Timer::new("Main Crawling Process");
        
        println!("👷 Starting {} worker threads...", self.config.workers);
        println!("🔍 Crawling: {}...\n", self.start_url);
        
        let visited_urls = Arc::new(Mutex::new(HashSet::new()));
        let urls_to_visit = Arc::new(Mutex::new(VecDeque::from(vec![self.start_url.clone()])));
        
        let mut handles = vec![];
        
        for worker_id in 0..self.config.workers {
            let visited = Arc::clone(&visited_urls);
            let to_visit = Arc::clone(&urls_to_visit);
            let config = self.config.clone();
            let stats = self.stats.clone();
            
            let handle = tokio::spawn(async move {
                worker_task(worker_id, visited, to_visit, config, stats).await;
            });
            handles.push(handle);
        }
        
        for handle in handles {
            let _ = handle.await;
        }
        
        self.stats.calculate_success_rate();
        
        // Performance monitoring end
        let total_pages = self.stats.pages_crawled.load(std::sync::atomic::Ordering::SeqCst);
        let total_links = self.stats.links_found.load(std::sync::atomic::Ordering::SeqCst);
        timer.print_detailed_stats(total_pages, total_links);
        
        Ok(self.stats.clone())
    }
}

// Worker task function
async fn worker_task(
    worker_id: usize,
    visited_urls: Arc<Mutex<HashSet<String>>>,
    urls_to_visit: Arc<Mutex<VecDeque<String>>>,
    config: CrawlerConfig,
    stats: CrawlerStats,
) {
    loop {
        // Get next URL to visit
        let url = {
            let mut urls = urls_to_visit.lock().await;
            urls.pop_front()
        };
        
        let url = match url {
            Some(url) => url,
            None => break,
        };
        
        // Check if already visited
        {
            let mut visited = visited_urls.lock().await;
            if visited.contains(&url) {
                continue;
            }
            if visited.len() >= config.max_pages {
                break;
            }
            visited.insert(url.clone());
            stats.increment_pages();
        }
        
        // Fetch and parse links
        match fetch_and_process(&url).await {
            Ok(new_links) => {
                stats.increment_links(new_links.len());
                
                // Add new links to queue
                let mut urls = urls_to_visit.lock().await;
                for link in new_links {
                    if parser::is_valid_url(&link) && !urls.contains(&link) {
                        urls.push_back(link);
                    }
                }
            }
            Err(e) => {
                stats.increment_errors();
                println!("❌ Worker {} error: {} - {}", worker_id, url, e);
            }
        }
        
        tokio::time::sleep(tokio::time::Duration::from_millis(config.delay_ms)).await;
    }
}

// Fetch and process function
async fn fetch_and_process(url: &str) -> Result<Vec<String>, String> {
    match parser::fetch_url(url).await {
        Ok(html_content) => {
            let links = parser::extract_links(&html_content, url);
            Ok(links)
        }
        Err(e) => Err(e.to_string())
    }
}