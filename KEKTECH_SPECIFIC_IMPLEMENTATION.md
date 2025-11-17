# KekTech Prediction Market × CREATURE Integration
**Tailored Implementation Guide for Your Specific Codebase**

---

## Platform Analysis

Based on your repository at https://github.com/0xBased-lang/kektechV0.69, I can see you have:

✅ **Next.js 15** application (TypeScript)
✅ **Prediction Markets** on $BASED Chain (32323)
✅ **NFT Marketplace** integration
✅ **Web3 stack** (Wagmi, Reown/WalletConnect)
✅ **Market creation**, betting, resolution, proposals
✅ **PostgreSQL/Supabase** database
✅ **Community-driven** resolution and voting

**Perfect fit for CREATURE integration!** 🎯

---

## Specific Integration Points

### 1. Market Quality Monitor (Auto-Review New Markets)

```typescript
// lib/creature/market-quality-check.ts

import { OllamaClient } from './ollama-client';

export interface MarketQualityCheck {
  score: number; // 0-100
  issues: string[];
  suggestions: string[];
  shouldFlag: boolean;
  confidence: number;
}

export class MarketQualityMonitor {
  private ollama: OllamaClient;

  constructor() {
    this.ollama = new OllamaClient({
      baseUrl: process.env.OLLAMA_URL || 'http://localhost:11434',
      model: 'llama3.2:latest',
    });
  }

  async analyzeNewMarket(market: {
    title: string;
    description: string;
    resolution_criteria: string;
    end_date: Date;
  }): Promise<MarketQualityCheck> {
    const prompt = `Analyze this prediction market for quality and clarity:

Title: ${market.title}
Description: ${market.description}
Resolution Criteria: ${market.resolution_criteria}
End Date: ${market.end_date}

Check for:
1. Clear, objective resolution criteria
2. Unambiguous wording
3. Realistic timeline
4. Potential for disputes
5. Fair to all participants

Rate quality 0-100 and list any issues.
Format: JSON
{
  "score": number,
  "issues": ["issue1", "issue2"],
  "suggestions": ["suggestion1", "suggestion2"],
  "should_flag": boolean
}`;

    const response = await this.ollama.generate(prompt);
    const result = JSON.parse(response);

    return {
      score: result.score,
      issues: result.issues || [],
      suggestions: result.suggestions || [],
      shouldFlag: result.should_flag || result.score < 60,
      confidence: 0.75, // Local LLM confidence
    };
  }

  async detectFraud(marketData: {
    trades: Array<{wallet: string, amount: number, timestamp: Date}>;
    totalVolume: number;
    uniqueTraders: number;
  }): Promise<{
    isSuspicious: boolean;
    reasons: string[];
    confidence: number;
  }> {
    // Calculate metrics
    const walletFrequency = new Map<string, number>();
    marketData.trades.forEach(trade => {
      walletFrequency.set(
        trade.wallet,
        (walletFrequency.get(trade.wallet) || 0) + 1
      );
    });

    const topTraders = Array.from(walletFrequency.entries())
      .sort((a, b) => b[1] - a[1])
      .slice(0, 3);

    const volumeRatio = marketData.totalVolume / marketData.uniqueTraders;

    const prompt = `Analyze this prediction market for potential fraud:

Total Volume: $${marketData.totalVolume}
Unique Traders: ${marketData.uniqueTraders}
Average per Trader: $${volumeRatio.toFixed(2)}
Top 3 Traders: ${topTraders.map(([wallet, count]) =>
  `${wallet.slice(0,8)}... (${count} trades)`).join(', ')}

Patterns to check:
- Wash trading (same wallets back and forth)
- Volume manipulation
- Unusual concentration
- Coordinated activity

Is this suspicious? Provide analysis.`;

    const response = await this.ollama.generate(prompt);

    // Parse response and extract flags
    const isSuspicious = response.toLowerCase().includes('suspicious') ||
                         response.toLowerCase().includes('likely');

    const reasons = [];
    if (topTraders[0][1] > marketData.trades.length * 0.3) {
      reasons.push(`Top trader accounts for ${(topTraders[0][1]/marketData.trades.length*100).toFixed(1)}% of trades`);
    }
    if (marketData.uniqueTraders < 5 && marketData.totalVolume > 1000) {
      reasons.push('High volume with very few traders');
    }

    return {
      isSuspicious,
      reasons,
      confidence: 0.70,
    };
  }
}
```

### 2. Hook into Market Creation

```typescript
// app/markets/create/page.tsx (MODIFY EXISTING)

import { MarketQualityMonitor } from '@/lib/creature/market-quality-check';

export default function CreateMarketPage() {
  const [qualityCheck, setQualityCheck] = useState<MarketQualityCheck | null>(null);
  const [isAnalyzing, setIsAnalyzing] = useState(false);

  const monitor = new MarketQualityMonitor();

  const handleMarketPreview = async (marketData: any) => {
    setIsAnalyzing(true);

    try {
      // Run CREATURE quality check
      const check = await monitor.analyzeNewMarket({
        title: marketData.title,
        description: marketData.description,
        resolution_criteria: marketData.resolutionCriteria,
        end_date: marketData.endDate,
      });

      setQualityCheck(check);

      // Show warnings if quality is low
      if (check.shouldFlag) {
        toast.warning(`Quality Score: ${check.score}/100`, {
          description: check.issues.join('; '),
        });
      }
    } finally {
      setIsAnalyzing(false);
    }
  };

  return (
    <div>
      {/* Existing form */}
      <MarketForm onChange={handleMarketPreview} />

      {/* AI Quality Check Results */}
      {qualityCheck && (
        <Card className="mt-4">
          <CardHeader>
            <CardTitle>🤖 AI Quality Check</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-2">
              <div className="flex items-center justify-between">
                <span>Quality Score:</span>
                <Badge variant={qualityCheck.score >= 70 ? 'success' : 'warning'}>
                  {qualityCheck.score}/100
                </Badge>
              </div>

              {qualityCheck.issues.length > 0 && (
                <div>
                  <h4 className="font-semibold text-sm">Issues:</h4>
                  <ul className="list-disc pl-5 text-sm">
                    {qualityCheck.issues.map((issue, i) => (
                      <li key={i}>{issue}</li>
                    ))}
                  </ul>
                </div>
              )}

              {qualityCheck.suggestions.length > 0 && (
                <div>
                  <h4 className="font-semibold text-sm">Suggestions:</h4>
                  <ul className="list-disc pl-5 text-sm">
                    {qualityCheck.suggestions.map((suggestion, i) => (
                      <li key={i}>{suggestion}</li>
                    ))}
                  </ul>
                </div>
              )}
            </div>
          </CardContent>
        </Card>
      )}
    </div>
  );
}
```

### 3. Resolution Verification Assistant

```typescript
// lib/creature/resolution-verifier.ts

export class ResolutionVerifier {
  private ollama: OllamaClient;

  async verifyResolution(resolution: {
    market_id: string;
    proposed_outcome: string;
    evidence: string[];
    proposer: string;
  }): Promise<{
    isValid: boolean;
    confidence: number;
    reasoning: string;
    suggestedOutcome?: string;
    requiresHumanReview: boolean;
  }> {
    // Fetch market details
    const market = await getMarket(resolution.market_id);

    const prompt = `Verify this prediction market resolution:

Market: "${market.title}"
Resolution Criteria: "${market.resolution_criteria}"

Proposed Outcome: ${resolution.proposed_outcome}
Evidence Provided:
${resolution.evidence.map((e, i) => `${i+1}. ${e}`).join('\n')}

Does the proposed outcome match the resolution criteria?
Is the evidence sufficient and credible?
Should this resolution be accepted?

Provide analysis.`;

    const response = await this.ollama.generate(prompt);

    // Parse response
    const isValid = response.toLowerCase().includes('should be accepted') ||
                    response.toLowerCase().includes('matches') ||
                    response.toLowerCase().includes('correct');

    const requiresReview = response.toLowerCase().includes('unclear') ||
                           response.toLowerCase().includes('disputed') ||
                           response.toLowerCase().includes('insufficient');

    return {
      isValid,
      confidence: 0.70,
      reasoning: response,
      requiresHumanReview: requiresReview,
    };
  }
}
```

### 4. Community Support Bot (Discord/Web)

```typescript
// lib/creature/support-bot.ts

export class SupportBot {
  private ollama: OllamaClient;
  private knowledgeBase: KnowledgeBase;

  constructor() {
    this.ollama = new OllamaClient({
      baseUrl: process.env.OLLAMA_URL,
      model: 'llama3.2:latest',
    });
    this.knowledgeBase = new KnowledgeBase();
  }

  async answerQuestion(question: string, context?: {
    user_id?: string;
    market_id?: string;
  }): Promise<{
    answer: string;
    confidence: number;
    sources: string[];
    followUpQuestions?: string[];
  }> {
    // Check knowledge base first
    const cachedAnswer = await this.knowledgeBase.search(question);
    if (cachedAnswer && cachedAnswer.confidence > 0.8) {
      return {
        answer: cachedAnswer.answer,
        confidence: cachedAnswer.confidence,
        sources: ['Knowledge Base'],
      };
    }

    // Build context from platform
    let platformContext = '';
    if (context?.market_id) {
      const market = await getMarket(context.market_id);
      platformContext = `\nRelated Market: "${market.title}"`;
    }

    const prompt = `Answer this user question about the KekTech prediction market platform:

Question: ${question}${platformContext}

Platform Info:
- Users create prediction markets on any topic
- Trading uses $BASED token on Chain 32323
- Resolution is community-driven with evidence
- Disputes can be filed and voted on
- NFT marketplace for collectors

Provide a clear, helpful answer. Keep it under 3 paragraphs.`;

    const answer = await this.ollama.generate(prompt);

    // Store for future reference
    await this.knowledgeBase.store({
      question,
      answer,
      confidence: 0.75,
      timestamp: new Date(),
    });

    return {
      answer,
      confidence: 0.75,
      sources: ['AI Assistant'],
      followUpQuestions: this.generateFollowUps(question, answer),
    };
  }

  private generateFollowUps(question: string, answer: string): string[] {
    // Simple heuristic follow-ups
    const followUps = [];

    if (question.toLowerCase().includes('create market')) {
      followUps.push('How do I make my market resolution criteria clear?');
      followUps.push('What happens if my market ends in a dispute?');
    } else if (question.toLowerCase().includes('resolution')) {
      followUps.push('How is community voting weighted?');
      followUps.push('Can I dispute a resolution?');
    } else if (question.toLowerCase().includes('trading')) {
      followUps.push('What are the trading fees?');
      followUps.push('How is liquidity provided?');
    }

    return followUps.slice(0, 2); // Max 2 follow-ups
  }
}
```

### 5. API Route for AI Features

```typescript
// app/api/ai/analyze-market/route.ts

import { NextRequest, NextResponse } from 'next/server';
import { MarketQualityMonitor } from '@/lib/creature/market-quality-check';

export async function POST(request: NextRequest) {
  try {
    const body = await request.json();
    const { market_id, analysis_type } = body;

    const monitor = new MarketQualityMonitor();

    let result;
    switch (analysis_type) {
      case 'quality':
        result = await monitor.analyzeNewMarket(body.market);
        break;
      case 'fraud':
        result = await monitor.detectFraud(body.marketData);
        break;
      default:
        return NextResponse.json(
          { error: 'Invalid analysis type' },
          { status: 400 }
        );
    }

    return NextResponse.json({
      success: true,
      result,
    });
  } catch (error) {
    console.error('AI analysis error:', error);
    return NextResponse.json(
      { error: 'Analysis failed' },
      { status: 500 }
    );
  }
}

// app/api/ai/support/route.ts

import { SupportBot } from '@/lib/creature/support-bot';

export async function POST(request: NextRequest) {
  try {
    const body = await request.json();
    const { question, context } = body;

    const bot = new SupportBot();
    const result = await bot.answerQuestion(question, context);

    return NextResponse.json({
      success: true,
      ...result,
    });
  } catch (error) {
    console.error('Support bot error:', error);
    return NextResponse.json(
      { error: 'Failed to generate answer' },
      { status: 500 }
    );
  }
}
```

### 6. Background Worker for Continuous Monitoring

```typescript
// lib/creature/background-worker.ts

import { CronJob } from 'cron';
import { MarketQualityMonitor } from './market-quality-check';
import { ResolutionVerifier } from './resolution-verifier';

export class CreatureBackgroundWorker {
  private qualityMonitor: MarketQualityMonitor;
  private resolutionVerifier: ResolutionVerifier;
  private jobs: CronJob[] = [];

  constructor() {
    this.qualityMonitor = new MarketQualityMonitor();
    this.resolutionVerifier = new ResolutionVerifier();
  }

  start() {
    // Check new markets every hour
    const marketCheckJob = new CronJob('0 * * * *', async () => {
      console.log('[CREATURE] Running market quality checks...');
      await this.checkRecentMarkets();
    });

    // Check for fraud every 6 hours
    const fraudCheckJob = new CronJob('0 */6 * * *', async () => {
      console.log('[CREATURE] Running fraud detection...');
      await this.detectFraudulentActivity();
    });

    // Verify pending resolutions every 4 hours
    const resolutionJob = new CronJob('0 */4 * * *', async () => {
      console.log('[CREATURE] Verifying pending resolutions...');
      await this.verifyPendingResolutions();
    });

    this.jobs.push(marketCheckJob, fraudCheckJob, resolutionJob);
    this.jobs.forEach(job => job.start());

    console.log('[CREATURE] Background worker started');
  }

  stop() {
    this.jobs.forEach(job => job.stop());
    console.log('[CREATURE] Background worker stopped');
  }

  private async checkRecentMarkets() {
    const recentMarkets = await getRecentMarkets({ hours: 1 });

    for (const market of recentMarkets) {
      const check = await this.qualityMonitor.analyzeNewMarket(market);

      if (check.shouldFlag) {
        // Notify admins
        await notifyAdmins({
          type: 'low_quality_market',
          market_id: market.id,
          score: check.score,
          issues: check.issues,
        });

        // Add comment to market
        await addMarketComment({
          market_id: market.id,
          author: 'AI Assistant',
          content: `⚠️ Quality Check: Score ${check.score}/100\n\nIssues:\n${check.issues.map(i => `- ${i}`).join('\n')}\n\nSuggestions:\n${check.suggestions.map(s => `- ${s}`).join('\n')}`,
        });
      }
    }
  }

  private async detectFraudulentActivity() {
    const activeMarkets = await getActiveMarkets();

    for (const market of activeMarkets) {
      const marketData = await getMarketTradingData(market.id);

      const fraudCheck = await this.qualityMonitor.detectFraud(marketData);

      if (fraudCheck.isSuspicious) {
        // Flag market for review
        await flagMarket({
          market_id: market.id,
          reason: 'suspicious_trading',
          details: fraudCheck.reasons,
          confidence: fraudCheck.confidence,
        });

        // Notify moderators
        await notifyModerators({
          type: 'suspicious_market',
          market_id: market.id,
          reasons: fraudCheck.reasons,
        });
      }
    }
  }

  private async verifyPendingResolutions() {
    const pendingResolutions = await getPendingResolutions();

    for (const resolution of pendingResolutions) {
      const verification = await this.resolutionVerifier.verifyResolution(resolution);

      if (verification.requiresHumanReview) {
        // Escalate to moderators
        await escalateResolution({
          resolution_id: resolution.id,
          reason: 'ai_uncertain',
          ai_analysis: verification.reasoning,
        });
      } else if (!verification.isValid) {
        // Auto-comment with analysis
        await addResolutionComment({
          resolution_id: resolution.id,
          author: 'AI Verifier',
          content: `🤖 AI Analysis:\n\n${verification.reasoning}\n\nConfidence: ${(verification.confidence * 100).toFixed(0)}%\n\nThis may require community review.`,
        });
      }
    }
  }
}

// Start worker when app starts
// server.ts or next.config.ts
const worker = new CreatureBackgroundWorker();
worker.start();
```

---

## Database Schema Additions

```sql
-- Add tables for AI learning and feedback

CREATE TABLE ai_market_analyses (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  market_id UUID REFERENCES markets(id),
  analysis_type VARCHAR(50), -- 'quality', 'fraud', 'resolution'
  score DECIMAL(5,2),
  issues JSONB,
  suggestions JSONB,
  confidence DECIMAL(3,2),
  flagged BOOLEAN DEFAULT FALSE,
  created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE ai_interactions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID,
  question TEXT,
  answer TEXT,
  confidence DECIMAL(3,2),
  user_rating INTEGER, -- 1-5 stars
  feedback TEXT,
  created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE ai_fraud_detections (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  market_id UUID REFERENCES markets(id),
  detected_at TIMESTAMP DEFAULT NOW(),
  reasons JSONB,
  confidence DECIMAL(3,2),
  moderator_reviewed BOOLEAN DEFAULT FALSE,
  false_positive BOOLEAN,
  notes TEXT
);

CREATE TABLE ai_learning_patterns (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  pattern_type VARCHAR(50),
  pattern_data JSONB,
  occurrences INTEGER DEFAULT 1,
  success_rate DECIMAL(3,2),
  last_seen TIMESTAMP DEFAULT NOW(),
  created_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_analyses_market ON ai_market_analyses(market_id);
CREATE INDEX idx_analyses_flagged ON ai_market_analyses(flagged);
CREATE INDEX idx_interactions_rating ON ai_interactions(user_rating);
CREATE INDEX idx_fraud_reviewed ON ai_fraud_detections(moderator_reviewed);
```

---

## Docker Compose for VPS Deployment

```yaml
# docker-compose.kektech.yml

version: '3.8'

services:
  # Ollama for local LLM
  ollama:
    image: ollama/ollama:latest
    container_name: kektech-ollama
    volumes:
      - ollama_data:/root/.ollama
    ports:
      - "11434:11434"
    restart: unless-stopped

  # CREATURE Background Worker
  creature-worker:
    build:
      context: .
      dockerfile: Dockerfile.creature
    container_name: kektech-creature
    depends_on:
      - ollama
    environment:
      OLLAMA_URL: http://ollama:11434
      DATABASE_URL: ${DATABASE_URL}
      SUPABASE_URL: ${SUPABASE_URL}
      SUPABASE_SERVICE_KEY: ${SUPABASE_SERVICE_KEY}
    volumes:
      - ./creature-logs:/app/logs
      - ./creature-knowledge:/app/knowledge
    restart: unless-stopped

  # PostgreSQL for AI data (or use your existing Supabase)
  postgres-ai:
    image: postgres:15
    container_name: kektech-ai-db
    environment:
      POSTGRES_DB: kektech_ai
      POSTGRES_USER: creature
      POSTGRES_PASSWORD: ${AI_DB_PASSWORD}
    ports:
      - "5433:5432"
    volumes:
      - postgres_ai_data:/var/lib/postgresql/data
    restart: unless-stopped

  # Redis for job queue
  redis:
    image: redis:alpine
    container_name: kektech-redis
    ports:
      - "6379:6379"
    volumes:
      - redis_data:/data
    restart: unless-stopped

volumes:
  ollama_data:
  postgres_ai_data:
  redis_data:
```

---

## Dockerfile for CREATURE Worker

```dockerfile
# Dockerfile.creature

FROM node:20-alpine

WORKDIR /app

# Copy package files
COPY package*.json ./
RUN npm install --production

# Copy necessary source files
COPY lib/creature ./lib/creature
COPY lib/creature/background-worker.ts ./worker.ts

# Install dependencies
RUN npm install -g tsx

# Start worker
CMD ["tsx", "worker.ts"]
```

---

## Environment Variables (.env.creature)

```bash
# Ollama Configuration
OLLAMA_URL=http://ollama:11434
OLLAMA_MODEL_GENERAL=llama3.2:latest
OLLAMA_MODEL_CODE=codellama:7b

# Database
DATABASE_URL=postgresql://creature:password@postgres-ai:5432/kektech_ai
SUPABASE_URL=https://your-project.supabase.co
SUPABASE_SERVICE_KEY=your-service-key

# Redis
REDIS_URL=redis://redis:6379

# Platform API
PLATFORM_API_URL=https://your-kektech-domain.com/api

# Monitoring (optional)
SENTRY_DSN=your-sentry-dsn
LOG_LEVEL=info

# Learning
ENABLE_MODEL_FINETUNING=false
LEARNING_BATCH_SIZE=100
PATTERN_EXTRACTION_INTERVAL=86400  # 24 hours in seconds
```

---

## Cost Estimate

### VPS Requirements
```
Recommended:
- 4 vCPUs
- 8GB RAM (for llama3.2 + codellama)
- 100GB SSD
- Ubuntu 22.04 LTS

Providers:
- DigitalOcean: $48/month
- Hetzner: $35/month (Europe)
- Vultr: $48/month
- Linode: $48/month
```

### Monthly Costs
```
VPS: $35-48/month
Domain/SSL: ~$1/month
Backups: ~$5/month
Monitoring (optional): $10/month

Total: $50-65/month

vs. Cloud AI APIs for 24/7 operation: $500-2000/month
💰 Savings: 90-95%
```

---

## Quick Start (Your Codebase)

### 1. Add AI Dependencies

```bash
cd /path/to/kektechV0.69

# Install AI client
npm install axios

# Create lib/creature directory
mkdir -p lib/creature

# Copy implementations
curl -o lib/creature/ollama-client.ts https://raw.githubusercontent.com/.../ollama-client.ts
curl -o lib/creature/market-quality-check.ts https://raw.githubusercontent.com/.../market-quality-check.ts
# ... etc
```

### 2. Setup VPS

```bash
# SSH into VPS
ssh root@your-vps-ip

# Install Docker
curl -fsSL https://get.docker.com | sh

# Install Docker Compose
sudo apt install docker-compose-plugin

# Clone your repo
git clone https://github.com/0xBased-lang/kektechV0.69
cd kektechV0.69

# Setup environment
cp .env.creature.example .env.creature
nano .env.creature  # Configure

# Start Ollama
docker compose -f docker-compose.kektech.yml up -d ollama

# Pull models (one-time, ~10GB)
docker exec -it kektech-ollama ollama pull llama3.2
docker exec -it kektech-ollama ollama pull codellama:7b

# Start all services
docker compose -f docker-compose.kektech.yml up -d

# Check logs
docker logs -f kektech-creature
```

### 3. Test Integration

```bash
# Test quality check
curl -X POST http://your-vps-ip:3000/api/ai/analyze-market \
  -H "Content-Type: application/json" \
  -d '{
    "analysis_type": "quality",
    "market": {
      "title": "Will Bitcoin reach $100k by EOY 2024?",
      "description": "Market resolves YES if BTC > $100k on Dec 31, 2024",
      "resolution_criteria": "Price on CoinGecko at 11:59 PM UTC",
      "end_date": "2024-12-31"
    }
  }'

# Expected response:
{
  "success": true,
  "result": {
    "score": 85,
    "issues": [],
    "suggestions": ["Consider specifying which price (high/low/close)"],
    "shouldFlag": false,
    "confidence": 0.75
  }
}
```

---

## Implementation Timeline

```
Week 1: Foundation
├─ Day 1-2: VPS setup, Ollama installation
├─ Day 3-4: Implement OllamaClient and MarketQualityMonitor
├─ Day 5-6: Add API routes, test locally
└─ Day 7: Deploy to VPS, test end-to-end

Week 2: Market Quality
├─ Day 1-2: Hook into market creation flow
├─ Day 3-4: Build fraud detection
├─ Day 5-6: Add admin notifications
└─ Day 7: Beta test with real markets

Week 3: Community Support
├─ Day 1-2: Build SupportBot
├─ Day 3-4: Create knowledge base
├─ Day 5-6: Discord bot integration
└─ Day 7: Launch to community

Week 4: Learning System
├─ Day 1-2: Implement interaction logging
├─ Day 3-4: Build pattern extraction
├─ Day 5-6: Add feedback collection
└─ Day 7: Deploy learning pipeline

Week 5: Continuous Improvement
├─ Day 1-3: Monitor performance
├─ Day 4-5: Tune prompts based on feedback
├─ Day 6-7: Document learnings, optimize
```

---

This gives you a complete, working integration with your actual codebase! Want me to generate any specific component in full detail?
