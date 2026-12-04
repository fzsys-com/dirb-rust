//! Directory brute forcer.

use reqwest::Client;
use std::collections::HashMap;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DirResult {
    pub path: String,
    pub status_code: u16,
    pub size: Option<u64>,
    pub content_type: Option<String>,
}

pub struct DirbScanner {
    client: Client,
    base_url: String,
    threads: usize,
    skip_codes: Vec<u16>,
}

impl DirbScanner {
    pub fn new(
        base_url: String,
        threads: usize,
        timeout_secs: u64,
        user_agent: Option<String>,
        skip_codes: Option<Vec<u16>>,
    ) -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_secs))
            .danger_accept_invalid_certs(true)
            .user_agent(user_agent.unwrap_or_else(|| "dirb-rust/0.1.0".to_string()))
            .build()
            .unwrap();
        
        Self {
            client,
            base_url,
            threads,
            skip_codes: skip_codes.unwrap_or_default(),
        }
    }

    pub async fn brute(&self, words: Vec<String>) -> Vec<DirResult> {
        let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(self.threads));
        let mut handles = Vec::new();
        
        for word in words {
            let client = self.client.clone();
            let base = self.base_url.clone();
            let word = word.clone();
            let skip = self.skip_codes.clone();
            let sem = semaphore.clone();
            
            handles.push(tokio::spawn(async move {
                let _permit = sem.acquire().await.unwrap();
                
                let url = format!("{}/{}", base.trim_end_matches('/'), word.trim_start_matches('/'));
                
                match client.get(&url).send().await {
                    Ok(resp) => {
                        let status = resp.status().as_u16();
                        
                        if skip.contains(&status) {
                            return None;
                        }
                        
                        Some(DirResult {
                            path: word,
                            status_code: status,
                            size: resp.content_length(),
                            content_type: resp.headers().get("content-type")
                                .map(|v| v.to_str().unwrap_or("").to_string()),
                        })
                    }
                    Err(_) => None,
                }
            }));
        }
        
        let mut results = Vec::new();
        for h in handles {
            if let Ok(Some(r)) = h.await {
                results.push(r);
            }
        }
        
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scanner_creation() {
        let scanner = DirbScanner::new(
            "https://example.com".to_string(),
            5,
            10,
            None,
            None,
        );
        assert!(!scanner.base_url.is_empty());
    }
}
