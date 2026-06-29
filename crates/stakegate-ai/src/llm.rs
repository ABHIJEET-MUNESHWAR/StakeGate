//! Optional LLM-backed advisor with graceful fallback to the heuristic.

use std::time::Duration;

use async_trait::async_trait;
use stakegate_resilience::with_timeout;

use crate::advisor::{StakeAdvice, YieldAdvisor};
use crate::heuristic::HeuristicAdvisor;

/// LLM connection config.
#[derive(Debug, Clone)]
pub struct LlmConfig {
    /// Chat-completions endpoint.
    pub endpoint: String,
    /// Model id.
    pub model: String,
    /// API key; empty disables the LLM (heuristic only).
    pub api_key: String,
    /// Per-call timeout.
    pub timeout: Duration,
}

impl Default for LlmConfig {
    fn default() -> Self {
        let endpoint = String::from("https://api.openai.com/v1/chat/completions");
        LlmConfig {
            endpoint,
            model: String::from("gpt-4o-mini"),
            api_key: String::new(),
            timeout: Duration::from_secs(4),
        }
    }
}

/// LLM advisor that always falls back to the heuristic on any failure.
pub struct LlmAdvisor {
    config: LlmConfig,
    fallback: HeuristicAdvisor,
    client: reqwest::Client,
}

impl LlmAdvisor {
    /// Construct from config.
    #[must_use]
    pub fn new(config: LlmConfig) -> Self {
        LlmAdvisor {
            config,
            fallback: HeuristicAdvisor,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl YieldAdvisor for LlmAdvisor {
    async fn advise(&self, apr_bps: u32, commission_bps: u32, uptime_bps: u32) -> StakeAdvice {
        let mut advice = self
            .fallback
            .advise(apr_bps, commission_bps, uptime_bps)
            .await;
        if self.config.api_key.is_empty() {
            return advice;
        }
        let prompt = format!(
            "Validator: {apr_bps}bps APR, {commission_bps}bps commission, {uptime_bps}bps uptime. One-sentence delegation note."
        );
        let req = self
            .client
            .post(&self.config.endpoint)
            .bearer_auth(&self.config.api_key)
            .json(&serde_json::json!({
                "model": self.config.model,
                "messages": [{"role": "user", "content": prompt}],
            }));
        if let Ok(Ok(resp)) = with_timeout(self.config.timeout, req.send()).await {
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(text) = json["choices"][0]["message"]["content"].as_str() {
                    advice.summary = text.trim().to_string();
                }
            }
        }
        advice
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn falls_back_without_key() {
        let a = LlmAdvisor::new(LlmConfig::default());
        let adv = a.advise(600, 300, 9_900).await;
        assert!(adv.net_apr_bps > 0);
    }
}
