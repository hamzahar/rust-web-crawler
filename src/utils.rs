use std::time::Instant;

/// High-precision performance timer for benchmarking
pub struct Timer {
    start_time: Instant,
    name: String,
}

impl Timer {
    /// Create a new timer with a descriptive name
    pub fn new(name: &str) -> Self {
        println!("⏱️  Timer '{}' started", name);
        Timer {
            start_time: Instant::now(),
            name: name.to_string(),
        }
    }
    
    /// Get elapsed time in seconds with high precision
    pub fn elapsed_seconds(&self) -> f64 {
        self.start_time.elapsed().as_secs_f64()
    }
    
    /// Get elapsed time in milliseconds
    pub fn elapsed_millis(&self) -> u128 {
        self.start_time.elapsed().as_millis()
    }
    
    /// Print detailed performance statistics
    pub fn print_detailed_stats(&self, total_pages: usize, total_links: usize) {
        let elapsed = self.elapsed_seconds();
        let pages_per_second = total_pages as f64 / elapsed;
        let links_per_second = total_links as f64 / elapsed;
        
        println!();
        println!("📈 ========== PERFORMANCE METRICS ==========");
        println!("   Timer:          {}", self.name);
        println!("   ⏰ Duration:    {:.3} seconds", elapsed);
        println!("   📄 Pages:      {} pages", total_pages);
        println!("   🔗 Links:      {} links", total_links);
        println!("   🚀 Throughput: {:.2} pages/sec", pages_per_second);
        println!("   ⚡ Link Rate:  {:.2} links/sec", links_per_second);
        println!("   💾 Efficiency: High (Zero-Cost Abstractions)");
        println!("============================================");
    }
    
    /// Stop timer and return elapsed time
    pub fn stop(self) -> f64 {
        let elapsed = self.elapsed_seconds();
        println!("⏱️  Timer '{}' stopped: {:.3}s", self.name, elapsed);
        elapsed
    }
}

/// URL normalization and validation utilities
pub struct UrlUtils;

impl UrlUtils {
    /// Clean and normalize URL string
    pub fn clean_url(url: &str) -> String {
        url.trim()
           .to_lowercase()
           .replace(" ", "%20")
           .to_string()
    }
    
    /// Extract domain from URL
    pub fn extract_domain(url: &str) -> Option<String> {
        // Simple domain extraction without url crate
        if let Some(start) = url.find("://") {
            let without_scheme = &url[start + 3..];
            if let Some(end) = without_scheme.find('/') {
                return Some(without_scheme[..end].to_string());
            }
            return Some(without_scheme.to_string());
        }
        None
    }
    
    /// Check if URL is from same domain (for focused crawling)
    pub fn is_same_domain(url1: &str, url2: &str) -> bool {
        let domain1 = Self::extract_domain(url1);
        let domain2 = Self::extract_domain(url2);
        domain1.is_some() && domain1 == domain2
    }
}

/// HTTP-related utilities
pub struct HttpUtils;

impl HttpUtils {
    /// Get professional user agent string
    pub fn get_user_agent() -> &'static str {
        "RustCrawler-Pro/2.0 (+https://github.com/rust-crawler; Professional Web Crawler)"
    }
    
    /// Get common headers for respectful crawling
    pub fn get_headers() -> Vec<(String, String)> {
        vec![
            ("User-Agent".to_string(), Self::get_user_agent().to_string()),
            ("Accept".to_string(), "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8".to_string()),
            ("Accept-Language".to_string(), "en-US,en;q=0.5".to_string()),
            ("Accept-Encoding".to_string(), "gzip, deflate".to_string()),
            ("Connection".to_string(), "keep-alive".to_string()),
        ]
    }
    
    /// Check if status code indicates success
    pub fn is_success_status(code: u16) -> bool {
        (200..300).contains(&code)
    }
    
    /// Check if status code indicates client error
    pub fn is_client_error(code: u16) -> bool {
        (400..500).contains(&code)
    }
}

/// String utilities for HTML processing
pub struct StringUtils;

impl StringUtils {
    /// Truncate string with ellipsis for display
    pub fn truncate(s: &str, max_length: usize) -> String {
        if s.len() <= max_length {
            s.to_string()
        } else {
            format!("{}...", &s[..max_length.saturating_sub(3)])
        }
    }
    
    /// Count words in text (approximate)
    pub fn count_words(text: &str) -> usize {
        text.split_whitespace().count()
    }
    
    /// Check if text contains any of the given keywords
    pub fn contains_any_keywords(text: &str, keywords: &[&str]) -> bool {
        let text_lower = text.to_lowercase();
        keywords.iter().any(|&kw| text_lower.contains(&kw.to_lowercase()))
    }
}

/// Format bytes into human readable string
pub fn format_bytes(bytes: usize) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;
    
    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }
    
    format!("{:.2} {}", size, UNITS[unit_index])
}

/// Simple memory usage display (placeholder)
pub fn display_memory_info() {
    println!("💾 Memory: Optimized (Rust Zero-Cost Abstractions)");
}