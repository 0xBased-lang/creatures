// Ollama Client for KekTech Integration
// Drop-in ready for lib/creature/ollama-client.ts

import axios, { AxiosInstance } from 'axios';

export interface OllamaConfig {
  baseUrl?: string;
  model?: string;
  temperature?: number;
  timeout?: number;
}

export interface GenerateOptions {
  model?: string;
  temperature?: number;
  maxTokens?: number;
}

export class OllamaClient {
  private client: AxiosInstance;
  private config: Required<OllamaConfig>;

  constructor(config: OllamaConfig = {}) {
    this.config = {
      baseUrl: config.baseUrl || process.env.OLLAMA_URL || 'http://localhost:11434',
      model: config.model || 'llama3.2:latest',
      temperature: config.temperature || 0.7,
      timeout: config.timeout || 120000, // 2 minutes
    };

    this.client = axios.create({
      baseURL: this.config.baseUrl,
      timeout: this.config.timeout,
      headers: {
        'Content-Type': 'application/json',
      },
    });
  }

  /**
   * Test connection to Ollama server
   */
  async testConnection(): Promise<boolean> {
    try {
      const response = await this.client.get('/api/tags');
      return response.status === 200;
    } catch (error) {
      console.error('Ollama connection test failed:', error);
      return false;
    }
  }

  /**
   * Generate text using Ollama
   */
  async generate(
    prompt: string,
    options: GenerateOptions = {}
  ): Promise<string> {
    try {
      const response = await this.client.post('/api/generate', {
        model: options.model || this.config.model,
        prompt,
        stream: false,
        options: {
          temperature: options.temperature || this.config.temperature,
          num_predict: options.maxTokens || 512,
        },
      });

      return response.data.response || '';
    } catch (error: any) {
      console.error('Ollama generation error:', error.message);
      throw new Error(`Failed to generate response: ${error.message}`);
    }
  }

  /**
   * Generate with JSON output
   */
  async generateJSON<T = any>(
    prompt: string,
    options: GenerateOptions = {}
  ): Promise<T> {
    const response = await this.generate(
      `${prompt}\n\nIMPORTANT: Respond ONLY with valid JSON, no other text.`,
      options
    );

    try {
      // Try to extract JSON if wrapped in markdown code blocks
      const jsonMatch = response.match(/```json\n([\s\S]*?)\n```/);
      const jsonStr = jsonMatch ? jsonMatch[1] : response;

      return JSON.parse(jsonStr.trim());
    } catch (error) {
      console.error('Failed to parse JSON response:', response);
      throw new Error('Invalid JSON response from Ollama');
    }
  }

  /**
   * Analyze code
   */
  async analyzeCode(code: string, question: string): Promise<string> {
    const prompt = `Analyze this code:\n\`\`\`\n${code.slice(0, 2000)}\n\`\`\`\n\nQuestion: ${question}\n\nAnswer concisely:`;

    return this.generate(prompt, {
      model: 'codellama:7b', // Use code model if available
      maxTokens: 300,
    });
  }

  /**
   * Summarize text
   */
  async summarize(text: string, maxWords: number = 100): Promise<string> {
    const prompt = `Summarize this in ${maxWords} words or less:\n\n${text.slice(0, 3000)}`;

    return this.generate(prompt, {
      maxTokens: Math.ceil(maxWords * 1.5),
    });
  }
}

// Singleton instance for convenience
let defaultClient: OllamaClient | null = null;

export function getOllamaClient(config?: OllamaConfig): OllamaClient {
  if (!defaultClient) {
    defaultClient = new OllamaClient(config);
  }
  return defaultClient;
}
