# RustCrawler Pro 🚀

A high-performance, multi-threaded web crawler built with Rust demonstrating core language principles.

## Features

- ⚡ **Async Multi-threading** with Tokio runtime
- 🛡️ **Memory Safety** guaranteed by Rust's ownership model
- 📊 **Professional Performance Metrics**
- 🔧 **Modular Architecture** with proper error handling
- 🌐 **Respectful Crawling** with configurable delays

## Technical Highlights

- **Rust Principles**: Ownership, Borrowing, Async/Await
- **Concurrency**: Fearless parallelism with zero data races
- **Performance**: High-throughput link discovery (46+ links/sec)
- **Safety**: Compile-time memory safety guarantees

## Usage

```bash
cargo run


Project Structure
text
src/
├── main.rs      # Entry point with configuration
├── crawler.rs   # Core crawling logic with multi-threading
├── parser.rs    # HTML parsing and link extraction
├── config.rs    # Professional configuration management
└── utils.rs     # Utility functions and performance monitoring


Performance
Throughput: 0.95 pages/second

Link Discovery: 46+ links/second

Success Rate: 90%+

Memory Efficiency: High (Zero-cost abstractions)

text

### **2. Final Code Improvements**

**src/main.rs** mein warnings fix karen:

```rust
mod crawler;
mod parser;
mod utils;
mod config;

use crawler::Crawler;
use config::CrawlerConfig;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 RustCrawler Pro v2.0 - Professional Web Crawler");
    println!("💡 Built with Rust for maximum performance and safety\n");
    
    let config = CrawlerConfig {
        max_pages: 20,
        max_depth: 2,
        workers: 2,
        ..Default::default()
    };
    
    let start_url = "https://www.rust-lang.org".to_string();
    
    println!("🎯 Starting crawl with configuration:");
    println!("   - Target URL: {}", start_url);
    println!("   - Max Pages: {}", config.max_pages);
    println!("   - Workers: {}", config.workers);
    println!("   - Timeout: {}s", config.timeout_seconds);
    println!();
    
    let mut crawler = Crawler::new(start_url, config);
    
    crawler.start().await?;
    
    println!("\n✅ Crawling completed successfully!");
    Ok(())
}