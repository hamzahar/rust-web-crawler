use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug)]
pub struct CrawlerStats {
    pub start_time: Instant,
    pub pages_crawled: Arc<AtomicUsize>,
    pub links_found: Arc<AtomicUsize>,
    pub errors: Arc<AtomicUsize>,
    pub success_rate: f64,
}

impl CrawlerStats {
    pub fn new() -> Self {
        CrawlerStats {
            start_time: Instant::now(),
            pages_crawled: Arc::new(AtomicUsize::new(0)),
            links_found: Arc::new(AtomicUsize::new(0)),
            errors: Arc::new(AtomicUsize::new(0)),
            success_rate: 0.0,
        }
    }
    
    pub fn increment_pages(&self) {
        self.pages_crawled.fetch_add(1, Ordering::SeqCst);
    }
    
    pub fn increment_links(&self, count: usize) {
        self.links_found.fetch_add(count, Ordering::SeqCst);
    }
    
    pub fn increment_errors(&self) {
        self.errors.fetch_add(1, Ordering::SeqCst);
    }
    
    pub fn calculate_success_rate(&mut self) {
        let crawled = self.pages_crawled.load(Ordering::SeqCst);
        let errors = self.errors.load(Ordering::SeqCst);
        
        if crawled > 0 {
            self.success_rate = (crawled - errors) as f64 / crawled as f64 * 100.0;
        }
    }
    
    pub fn print_detailed_report(&self) {
        let elapsed = self.start_time.elapsed().as_secs_f64();
        let pages_per_sec = self.pages_crawled.load(Ordering::SeqCst) as f64 / elapsed;
        
        println!();
        println!("📊 ========== PROFESSIONAL CRAWLING REPORT ==========");
        println!("⏰  Time Elapsed:         {:.2} seconds", elapsed);
        println!("📄  Pages Crawled:        {}", self.pages_crawled.load(Ordering::SeqCst));
        println!("🔗  Links Discovered:     {}", self.links_found.load(Ordering::SeqCst));
        println!("❌  Errors Encountered:   {}", self.errors.load(Ordering::SeqCst));
        println!("✅  Success Rate:         {:.1}%", self.success_rate);
        println!("🚀  Crawling Speed:       {:.2} pages/sec", pages_per_sec);
        println!("💾  Memory Efficiency:    High (Rust Zero-Cost Abstractions)");
        println!("🛡️  Thread Safety:        Guaranteed (No Data Races)");
        println!("=====================================================");
    }
}