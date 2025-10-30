use reqwest;
use scraper::{Html, Selector};
use crate::utils::{HttpUtils, UrlUtils};

pub async fn fetch_url(url: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let client = reqwest::Client::new();
    let response = client
        .get(url)
        .header("User-Agent", HttpUtils::get_user_agent())
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await?;
    
    if !HttpUtils::is_success_status(response.status().as_u16()) {
        return Err(format!("HTTP {}: {}", response.status(), url).into());
    }
    
    let html_content = response.text().await?;
    Ok(html_content)
}

pub fn extract_links(html: &str, base_url: &str) -> Vec<String> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("a[href]").unwrap();
    
    let mut links = Vec::new();
    
    for element in document.select(&selector) {
        if let Some(href) = element.value().attr("href") {
            let absolute_url = make_absolute_url(href, base_url);
            if let Some(url) = absolute_url {
                let cleaned_url = UrlUtils::clean_url(&url);
                if should_crawl_url(&cleaned_url) {
                    links.push(cleaned_url);
                }
            }
        }
    }
    
    links
}

/// Convert relative URL to absolute URL
fn make_absolute_url(href: &str, base_url: &str) -> Option<String> {
    if href.starts_with("http://") || href.starts_with("https://") {
        return Some(href.to_string());
    }
    
    if href.starts_with("//") {
        return Some(format!("https:{}", href));
    }
    
    if href.starts_with('/') {
        if let Some(domain) = UrlUtils::extract_domain(base_url) {
            return Some(format!("https://{}{}", domain, href));
        }
    }
    
    // For relative paths
    if !href.starts_with('#') && !href.starts_with('?') {
        let base_without_filename = base_url.rsplitn(2, '/').last().unwrap_or(base_url);
        return Some(format!("{}/{}", base_without_filename, href));
    }
    
    None
}

fn should_crawl_url(url: &str) -> bool {
    // Filter out common non-html resources
    let excluded_extensions = [".pdf", ".jpg", ".png", ".gif", ".zip", ".exe", ".css", ".js"];
    !excluded_extensions.iter().any(|ext| url.to_lowercase().ends_with(ext))
}

pub fn is_valid_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}