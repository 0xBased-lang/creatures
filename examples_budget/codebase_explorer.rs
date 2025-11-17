// Budget-Friendly Codebase Explorer
// Cost target: $0.10-0.50 per repository analysis

use std::path::{Path, PathBuf};
use std::fs;
use walkdir::WalkDir;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CodeInsight {
    pub file_path: PathBuf,
    pub complexity: usize,
    pub functions: Vec<String>,
    pub imports: Vec<String>,
    pub patterns: Vec<String>,
    pub issues: Vec<String>,
    pub confidence: f64,
}

#[derive(Debug)]
pub struct CodebaseExplorerConfig {
    pub max_cells: usize,
    pub max_files_to_analyze: usize,
    pub use_local_llm_threshold: usize, // Complexity threshold for local vs cloud
    pub enable_cache: bool,
}

impl CodebaseExplorerConfig {
    pub fn ultra_budget() -> Self {
        Self {
            max_cells: 3,
            max_files_to_analyze: 10,
            use_local_llm_threshold: 100, // Use local for complexity < 100
            enable_cache: true,
        }
    }

    pub fn moderate_budget() -> Self {
        Self {
            max_cells: 8,
            max_files_to_analyze: 50,
            use_local_llm_threshold: 50,
            enable_cache: true,
        }
    }
}

pub struct CodebaseExplorer {
    config: CodebaseExplorerConfig,
    insights: Vec<CodeInsight>,
    cache: HashMap<String, CodeInsight>,
}

impl CodebaseExplorer {
    pub fn new(config: CodebaseExplorerConfig) -> Self {
        Self {
            config,
            insights: Vec::new(),
            cache: HashMap::new(),
        }
    }

    /// Main entry point - analyze entire codebase
    pub async fn analyze_repository(&mut self, repo_path: &Path) -> Result<RepositoryReport> {
        println!("🔍 Starting codebase analysis (Budget Mode)");

        // Phase 1: Local file discovery (FREE)
        let files = self.discover_files(repo_path)?;
        println!("✓ Discovered {} files", files.len());

        // Phase 2: Quick local analysis (FREE)
        let scored_files = self.score_files_locally(&files)?;
        println!("✓ Analyzed file importance locally");

        // Phase 3: Select top-N files for deep analysis
        let top_files = self.select_top_files(scored_files, self.config.max_files_to_analyze);
        println!("✓ Selected {} files for deep analysis", top_files.len());

        // Phase 4: Deep analysis (COSTS MONEY - but minimal)
        let insights = self.analyze_files_deep(&top_files).await?;
        println!("✓ Generated {} insights", insights.len());

        // Phase 5: Synthesize report (ONE FINAL API CALL)
        let report = self.synthesize_report(insights).await?;
        println!("✓ Report generated");

        Ok(report)
    }

    /// Discover all relevant files (local, free)
    fn discover_files(&self, repo_path: &Path) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();

        for entry in WalkDir::new(repo_path)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| !self.should_skip(e.path()))
        {
            let entry = entry?;
            if entry.file_type().is_file() {
                if let Some(ext) = entry.path().extension() {
                    if self.is_code_file(ext) {
                        files.push(entry.path().to_path_buf());
                    }
                }
            }
        }

        Ok(files)
    }

    /// Local complexity scoring (free, fast)
    fn score_files_locally(&self, files: &[PathBuf]) -> Result<Vec<(PathBuf, f64)>> {
        let mut scored = Vec::new();

        for file in files {
            let content = fs::read_to_string(file)?;
            let score = self.calculate_importance_heuristic(&content, file);
            scored.push((file.clone(), score));
        }

        // Sort by importance
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        Ok(scored)
    }

    /// Heuristic importance calculation (no LLM needed)
    fn calculate_importance_heuristic(&self, content: &str, path: &Path) -> f64 {
        let mut score = 0.0;

        // File name hints
        if path.file_name().unwrap().to_str().unwrap().contains("main") {
            score += 10.0;
        }
        if path.file_name().unwrap().to_str().unwrap().contains("lib") {
            score += 8.0;
        }
        if path.to_str().unwrap().contains("test") {
            score -= 5.0; // De-prioritize tests
        }

        // Content analysis
        let lines = content.lines().count();
        score += (lines as f64 / 100.0).min(10.0); // Longer = more important (capped)

        // Pattern detection
        if content.contains("pub struct") {
            score += 3.0;
        }
        if content.contains("pub fn") {
            score += 2.0;
        }
        if content.contains("impl") {
            score += 2.0;
        }
        if content.contains("mod ") {
            score += 5.0; // Module definitions are important
        }

        // API indicators
        if content.contains("pub trait") {
            score += 5.0;
        }
        if content.contains("pub enum") {
            score += 3.0;
        }

        score
    }

    /// Select top N files
    fn select_top_files(&self, scored: Vec<(PathBuf, f64)>, n: usize) -> Vec<PathBuf> {
        scored.into_iter()
            .take(n)
            .map(|(path, _)| path)
            .collect()
    }

    /// Deep analysis using LLMs (budget-conscious)
    async fn analyze_files_deep(&mut self, files: &[PathBuf]) -> Result<Vec<CodeInsight>> {
        let mut insights = Vec::new();

        for file in files {
            println!("  Analyzing: {}", file.display());

            // Check cache first
            let cache_key = format!("{:?}", file);
            if self.config.enable_cache && self.cache.contains_key(&cache_key) {
                println!("    ✓ Cache hit (FREE)");
                insights.push(self.cache[&cache_key].clone());
                continue;
            }

            let content = fs::read_to_string(file)?;

            // Local pre-analysis
            let complexity = self.calculate_complexity(&content);
            let functions = self.extract_functions(&content);
            let imports = self.extract_imports(&content);

            // Decide: Local LLM or Cloud LLM?
            let insight = if complexity < self.config.use_local_llm_threshold {
                println!("    ✓ Using local LLM (FREE)");
                self.analyze_with_local_llm(&content, file, complexity, &functions, &imports).await?
            } else {
                println!("    ✓ Using cloud LLM ($)");
                self.analyze_with_cloud_llm(&content, file, complexity, &functions, &imports).await?
            };

            // Cache result
            if self.config.enable_cache {
                self.cache.insert(cache_key, insight.clone());
            }

            insights.push(insight);
        }

        Ok(insights)
    }

    /// Calculate cyclomatic complexity (local)
    fn calculate_complexity(&self, content: &str) -> usize {
        let mut complexity = 1; // Base complexity

        // Simple heuristic
        complexity += content.matches("if ").count();
        complexity += content.matches("else ").count();
        complexity += content.matches("for ").count();
        complexity += content.matches("while ").count();
        complexity += content.matches("match ").count();
        complexity += content.matches("&&").count();
        complexity += content.matches("||").count();

        complexity
    }

    /// Extract function signatures (local)
    fn extract_functions(&self, content: &str) -> Vec<String> {
        let mut functions = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("fn ") || trimmed.starts_with("pub fn ") {
                if let Some(sig) = trimmed.split('{').next() {
                    functions.push(sig.trim().to_string());
                }
            }
        }

        functions
    }

    /// Extract imports (local)
    fn extract_imports(&self, content: &str) -> Vec<String> {
        let mut imports = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("use ") {
                imports.push(trimmed.to_string());
            }
        }

        imports
    }

    /// Analyze with local LLM (Ollama)
    async fn analyze_with_local_llm(
        &self,
        content: &str,
        file: &Path,
        complexity: usize,
        functions: &[String],
        imports: &[String],
    ) -> Result<CodeInsight> {
        // Minimal prompt to save tokens
        let prompt = format!(
            "File: {}\nComplexity: {}\nFunctions: {}\n\nBriefly describe purpose and patterns (max 50 words):",
            file.display(),
            complexity,
            functions.len()
        );

        // Call Ollama (local, free)
        let response = self.call_ollama(&prompt).await?;

        Ok(CodeInsight {
            file_path: file.to_path_buf(),
            complexity,
            functions: functions.to_vec(),
            imports: imports.to_vec(),
            patterns: self.extract_patterns_from_response(&response),
            issues: Vec::new(), // Local LLM not great at finding issues
            confidence: 0.7, // Lower confidence for local
        })
    }

    /// Analyze with cloud LLM (OpenRouter)
    async fn analyze_with_cloud_llm(
        &self,
        content: &str,
        file: &Path,
        complexity: usize,
        functions: &[String],
        imports: &[String],
    ) -> Result<CodeInsight> {
        // More detailed prompt for cloud (worth the cost)
        let prompt = format!(
            "Analyze this code file:\n\nPath: {}\nComplexity: {}\n\nCode sample:\n{}\n\n\
            Provide:\n\
            1. Purpose (1 sentence)\n\
            2. Key patterns used\n\
            3. Potential issues\n\
            Keep response under 100 words.",
            file.display(),
            complexity,
            &content[..content.len().min(1000)] // First 1000 chars only
        );

        // Call OpenRouter (costs money but better quality)
        let response = self.call_openrouter(&prompt, "openai/gpt-3.5-turbo").await?;

        Ok(CodeInsight {
            file_path: file.to_path_buf(),
            complexity,
            functions: functions.to_vec(),
            imports: imports.to_vec(),
            patterns: self.extract_patterns_from_response(&response),
            issues: self.extract_issues_from_response(&response),
            confidence: 0.9, // Higher confidence for cloud
        })
    }

    /// Synthesize final report (one cloud LLM call)
    async fn synthesize_report(&self, insights: Vec<CodeInsight>) -> Result<RepositoryReport> {
        // Compress insights into prompt
        let summary = insights.iter()
            .map(|i| format!("{}: complexity={}, patterns={:?}",
                i.file_path.display(), i.complexity, i.patterns))
            .collect::<Vec<_>>()
            .join("\n");

        let prompt = format!(
            "Summarize this codebase analysis in 200 words:\n\n{}\n\n\
            Include:\n\
            1. Overall architecture\n\
            2. Key components\n\
            3. Technology stack\n\
            4. Notable patterns\n\
            5. Recommendations",
            summary
        );

        let summary_text = self.call_openrouter(&prompt, "openai/gpt-3.5-turbo").await?;

        Ok(RepositoryReport {
            insights,
            summary: summary_text,
            total_files_analyzed: insights.len(),
            total_complexity: insights.iter().map(|i| i.complexity).sum(),
        })
    }

    // Helper methods

    fn should_skip(&self, path: &Path) -> bool {
        let path_str = path.to_str().unwrap_or("");
        path_str.contains("node_modules") ||
        path_str.contains("target") ||
        path_str.contains(".git") ||
        path_str.contains("vendor")
    }

    fn is_code_file(&self, ext: &std::ffi::OsStr) -> bool {
        matches!(ext.to_str().unwrap_or(""),
            "rs" | "py" | "js" | "ts" | "go" | "java" | "c" | "cpp" | "h" | "hpp"
        )
    }

    async fn call_ollama(&self, prompt: &str) -> Result<String> {
        // Implementation would call Ollama API
        // For now, placeholder
        Ok("Local LLM response".to_string())
    }

    async fn call_openrouter(&self, prompt: &str, model: &str) -> Result<String> {
        // Implementation would call OpenRouter API
        // For now, placeholder
        Ok("Cloud LLM response".to_string())
    }

    fn extract_patterns_from_response(&self, response: &str) -> Vec<String> {
        // Parse patterns from LLM response
        vec![]
    }

    fn extract_issues_from_response(&self, response: &str) -> Vec<String> {
        // Parse issues from LLM response
        vec![]
    }
}

#[derive(Debug, Serialize)]
pub struct RepositoryReport {
    pub insights: Vec<CodeInsight>,
    pub summary: String,
    pub total_files_analyzed: usize,
    pub total_complexity: usize,
}

// Example usage
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = CodebaseExplorerConfig::ultra_budget();
    let mut explorer = CodebaseExplorer::new(config);

    let report = explorer.analyze_repository(Path::new("/path/to/repo")).await?;

    println!("\n📊 Repository Analysis Report");
    println!("Files analyzed: {}", report.total_files_analyzed);
    println!("Total complexity: {}", report.total_complexity);
    println!("\nSummary:\n{}", report.summary);

    // Estimate cost
    println!("\n💰 Estimated cost: $0.10 - $0.50");

    Ok(())
}
