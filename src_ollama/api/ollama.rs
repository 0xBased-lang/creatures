// MIT License
//
// Copyright (c) 2024 Based Labs
// Ollama Client for CREATURE - Zero-cost local LLM integration
//
// This client allows CREATURE to run entirely on local LLMs via Ollama
// with NO API costs, perfect for privacy-sensitive or budget-conscious use cases.

use serde::{Deserialize, Serialize};
use std::error::Error;
use reqwest;

/// Configuration for Ollama client
#[derive(Debug, Clone)]
pub struct OllamaConfig {
    pub base_url: String,
    pub model_general: String,    // For general thoughts (llama3.2)
    pub model_code: String,        // For code analysis (codellama)
    pub model_fast: String,        // For quick operations (phi3:mini)
    pub temperature: f64,
    pub timeout_secs: u64,
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            base_url: "http://localhost:11434".to_string(),
            model_general: "llama3.2:latest".to_string(),
            model_code: "codellama:7b".to_string(),
            model_fast: "phi3:mini".to_string(),
            temperature: 0.7,
            timeout_secs: 120,
        }
    }
}

#[derive(Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
    options: OllamaOptions,
}

#[derive(Serialize)]
struct OllamaOptions {
    temperature: f64,
    top_p: f64,
    top_k: i32,
    num_predict: i32,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
    #[allow(dead_code)]
    done: bool,
}

/// Ollama client for local LLM inference
pub struct OllamaClient {
    client: reqwest::Client,
    config: OllamaConfig,
}

impl OllamaClient {
    /// Create new Ollama client with custom config
    pub fn new(config: OllamaConfig) -> Result<Self, Box<dyn Error>> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_secs))
            .build()?;

        Ok(Self { client, config })
    }

    /// Create new Ollama client with default config
    pub fn with_defaults() -> Result<Self, Box<dyn Error>> {
        Self::new(OllamaConfig::default())
    }

    /// Test connection to Ollama server
    pub async fn test_connection(&self) -> Result<(), Box<dyn Error>> {
        let url = format!("{}/api/tags", self.config.base_url);
        let response = self.client.get(&url).send().await?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(format!("Cannot connect to Ollama at {}", self.config.base_url).into())
        }
    }

    /// Generate text using Ollama
    pub async fn generate(
        &self,
        prompt: &str,
        model: &str,
        max_tokens: i32,
    ) -> Result<String, Box<dyn Error>> {
        let url = format!("{}/api/generate", self.config.base_url);

        let request = OllamaRequest {
            model: model.to_string(),
            prompt: prompt.to_string(),
            stream: false,
            options: OllamaOptions {
                temperature: self.config.temperature,
                top_p: 0.9,
                top_k: 40,
                num_predict: max_tokens,
            },
        };

        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(format!("Ollama API returned HTTP {}", response.status()).into());
        }

        let result: OllamaResponse = response.json().await?;
        Ok(result.response)
    }

    /// Generate text using general model
    pub async fn generate_general(&self, prompt: &str) -> Result<String, Box<dyn Error>> {
        self.generate(prompt, &self.config.model_general, 512).await
    }

    /// Generate text using code model
    pub async fn generate_code(&self, prompt: &str) -> Result<String, Box<dyn Error>> {
        self.generate(prompt, &self.config.model_code, 512).await
    }

    /// Generate text using fast model
    pub async fn generate_fast(&self, prompt: &str) -> Result<String, Box<dyn Error>> {
        self.generate(prompt, &self.config.model_fast, 256).await
    }

    /// Analyze code
    pub async fn analyze_code(
        &self,
        code: &str,
        question: &str,
    ) -> Result<String, Box<dyn Error>> {
        let prompt = format!(
            "Code:\n```\n{}\n```\n\nQuestion: {}\n\nAnswer briefly:",
            &code[..code.len().min(2000)],  // Limit code length for context
            question
        );

        self.generate_code(&prompt).await
    }

    /// Summarize text
    pub async fn summarize(&self, text: &str, max_words: usize) -> Result<String, Box<dyn Error>> {
        let prompt = format!(
            "Summarize this in {} words or less:\n\n{}\n\nSummary:",
            max_words,
            &text[..text.len().min(3000)]
        );

        self.generate_fast(&prompt).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ollama_connection() {
        let client = OllamaClient::with_defaults().unwrap();
        match client.test_connection().await {
            Ok(_) => println!("✓ Ollama connection successful"),
            Err(e) => println!("✗ Ollama connection failed: {} (is Ollama running?)", e),
        }
    }

    #[tokio::test]
    #[ignore]  // Only run when Ollama is available
    async fn test_generate() {
        let client = OllamaClient::with_defaults().unwrap();
        let result = client.generate_fast("Say hello in one word:").await;

        match result {
            Ok(response) => {
                println!("✓ Generated: {}", response);
                assert!(!response.is_empty());
            },
            Err(e) => panic!("Generation failed: {}", e),
        }
    }

    #[tokio::test]
    #[ignore]
    async fn test_code_analysis() {
        let client = OllamaClient::with_defaults().unwrap();
        let code = r#"
fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}
"#;

        let result = client.analyze_code(code, "What does this function do?").await;

        match result {
            Ok(analysis) => {
                println!("✓ Analysis: {}", analysis);
                assert!(analysis.to_lowercase().contains("fibonacci") ||
                        analysis.to_lowercase().contains("recursive"));
            },
            Err(e) => panic!("Analysis failed: {}", e),
        }
    }
}
