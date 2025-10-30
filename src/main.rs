mod crawler;
mod parser;
mod utils;
mod config;

use crawler::Crawler;
use config::CrawlerConfig;
use crate::utils::UrlUtils;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 RustCrawler Pro v2.0 - Professional Web Crawler");
    println!("💡 Built with Rust for maximum performance and safety\n");
    
    // Professional configuration
    let config = CrawlerConfig {
        max_pages: 20,
        max_depth: 2,
        workers: 2,
        ..Default::default()
    };
    
    let start_url = "https://www.rust-lang.org".to_string();
    
    // URL cleaning example
    let clean_url = UrlUtils::clean_url(&start_url);
    println!("🎯 Starting crawl with configuration:");
    println!("   - Target URL: {}", clean_url);
    println!("   - Max Pages: {}", config.max_pages);
    println!("   - Workers: {}", config.workers);
    println!("   - Timeout: {}s", config.timeout_seconds);
    println!();
    
    let mut crawler = Crawler::new(start_url, config);
    
    match crawler.start().await {
        Ok(stats) => {
            stats.print_detailed_report();
            println!("\n✅ Crawling completed successfully!");
        }
        Err(e) => {
            eprintln!("❌ Crawling failed: {}", e);
            std::process::exit(1);
        }
    }
    
    Ok(())
}