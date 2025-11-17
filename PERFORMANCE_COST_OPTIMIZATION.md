# Performance & Cost Optimization Guide

**Maximize Performance, Minimize Costs**

This guide provides comprehensive strategies to optimize the KekTech CREATURE AI system for both performance and cost-effectiveness while maintaining production quality.

## Table of Contents

1. [Cost Optimization](#1-cost-optimization)
2. [Performance Optimization](#2-performance-optimization)
3. [Database Optimization](#3-database-optimization)
4. [AI/LLM Optimization](#4-aillm-optimization)
5. [Caching Strategy](#5-caching-strategy)
6. [Resource Management](#6-resource-management)
7. [Network Optimization](#7-network-optimization)
8. [Monitoring & Metrics](#8-monitoring--metrics)

---

## 1. Cost Optimization

### 1.1 Current Cost Baseline

**Minimum Monthly Costs (100% Local):**

```
┌─────────────────────────────────────────┐
│  Monthly Cost Breakdown (All Local)     │
├─────────────────────────────────────────┤
│  VPS (Hetzner CPX31)         $13.00    │
│  Domain (.com)               $ 1.00    │
│  ─────────────────────────────────────  │
│  Total per month:            $14.00    │
│  Total per year:             $168.00   │
│                                         │
│  Cost per 1000 analyses:     $0.00     │
│  (Unlimited with local Ollama!)        │
└─────────────────────────────────────────┘
```

**If Using Cloud LLM Fallback (10% of requests):**

```
Assumptions:
- 10,000 market analyses/month
- 10% use Claude (1,000 requests)
- Average 1,000 tokens per request

Cost calculation:
- Claude 3 Haiku: $0.25 per 1M input tokens
- 1,000 requests × 1,000 tokens = 1M tokens
- Cost: $0.25/month for cloud fallback

Total: $14.25/month ($171/year)
```

### 1.2 Downgrade VPS (If Low Traffic)

**For <1,000 markets/day:**

```
Current: Hetzner CPX31
- 4 vCPU, 8 GB RAM, 160 GB
- Cost: $13/month

Downgrade to: Hetzner CPX21
- 3 vCPU, 4 GB RAM, 80 GB
- Cost: $6.50/month
- Savings: $6.50/month ($78/year)
```

**Migration steps:**

```bash
# 1. Create full backup
/opt/kektech/scripts/backup-database.sh

# 2. Create new smaller VPS
# (via Hetzner console)

# 3. Follow VPS_DEPLOYMENT_GUIDE.md on new VPS

# 4. Restore data
# See DISASTER_RECOVERY_PLAN.md §3.1

# 5. Update DNS to new IP

# 6. Delete old VPS
```

**When to downgrade:**
- <500 users
- <1,000 markets/day
- Peak CPU <50%
- Peak memory <3 GB

### 1.3 Use Smaller AI Models

**Model Size vs. Cost:**

| Model | Size | RAM Needed | Speed | Quality | Use Case |
|-------|------|------------|-------|---------|----------|
| **llama3.2** | 2 GB | 4 GB | 3-5s | 90% | General, high quality |
| **phi3:mini** | 2.2 GB | 3 GB | 1-2s | 85% | Fast, good enough |
| **tinyllama** | 600 MB | 1 GB | 0.5-1s | 70% | Ultra-fast, basic |

**Hybrid Strategy:**

```typescript
// lib/creature/smart-router.ts

export class SmartModelRouter {
  selectModel(task: string, priority: 'fast' | 'quality'): string {
    // High-value tasks: Use best model
    if (task === 'fraud_detection' || task === 'dispute_resolution') {
      return 'llama3.2:latest';
    }

    // Simple tasks: Use fast model
    if (task === 'simple_question' || priority === 'fast') {
      return 'phi3:mini';
    }

    // Default: Balanced
    return 'llama3.2:latest';
  }

  async generate(prompt: string, task: string): Promise<string> {
    const model = this.selectModel(task, 'quality');
    return ollamaClient.generate(prompt, { model });
  }
}
```

**Savings:**
- Switching simple tasks to phi3 → 50% faster, same RAM
- Switching to tinyllama for basic tasks → Can run on 2 GB VPS

### 1.4 Optimize AI Prompts

**Shorter prompts = lower latency + lower cost (if using cloud fallback)**

```typescript
// ❌ BAD: Verbose prompt (1,500 tokens)
const verbosePrompt = `
You are an AI assistant helping to analyze prediction markets.
Please carefully review the following market and provide a detailed
analysis of its quality, considering factors such as clarity,
resolution criteria, timeframe, and potential issues.

Market Title: ${market.title}
Market Description: ${market.description}
Resolution Criteria: ${market.resolution_criteria}
End Date: ${market.end_date}

Please provide your analysis in the following format:
1. Quality Score (0-100)
2. Is Approved (yes/no)
3. List of Issues
4. List of Suggestions

Thank you!
`;

// ✅ GOOD: Concise prompt (300 tokens)
const concisePrompt = `Analyze prediction market quality.

Title: ${market.title}
Description: ${market.description.slice(0, 500)}
Resolution: ${market.resolution_criteria.slice(0, 300)}
End: ${market.end_date}

Return JSON:
{
  "score": 0-100,
  "approved": boolean,
  "issues": ["..."],
  "suggestions": ["..."]
}`;
```

**Savings:**
- 80% fewer input tokens
- 2x faster generation
- If using cloud: 80% cost reduction

### 1.5 Reduce Backup Retention

**Current: 30 days → Optimize: 14 days**

```bash
# Edit backup script
sed -i 's/RETENTION_DAYS=30/RETENTION_DAYS=14/' /opt/kektech/scripts/backup-database.sh

# Clean old backups immediately
find /backup/postgresql -name "*.sql.gz" -mtime +14 -delete
```

**Savings:**
- ~10-20 GB disk space
- May allow downgrading to smaller VPS

### 1.6 Cost Tracking Dashboard

**Track actual costs over time:**

```bash
# Create cost tracking script
cat > /opt/kektech/scripts/track-costs.sh << 'EOF'
#!/bin/bash

# Monthly costs
VPS_COST=13.00  # Update with your VPS cost
DOMAIN_COST=1.00

# Calculate cloud API costs (if using fallback)
CLOUD_REQUESTS=$(docker exec kektech-postgres psql -U kektech_user -d kektech_db -t -c \
  "SELECT COUNT(*) FROM ai_interactions WHERE created_at > NOW() - INTERVAL '30 days' AND response_data->'provider' = '\"claude\"';")

# Assume $0.25 per 1000 requests (rough estimate)
CLOUD_COST=$(echo "scale=2; $CLOUD_REQUESTS * 0.00025" | bc)

TOTAL=$(echo "scale=2; $VPS_COST + $DOMAIN_COST + $CLOUD_COST" | bc)

echo "===================================="
echo "Monthly Cost Report"
echo "===================================="
echo "VPS:           \$$VPS_COST"
echo "Domain:        \$$DOMAIN_COST"
echo "Cloud API:     \$$CLOUD_COST ($CLOUD_REQUESTS requests)"
echo "------------------------------------"
echo "Total:         \$$TOTAL/month"
echo "Projected:     \$$(echo \"scale=2; $TOTAL * 12\" | bc)/year"
echo "===================================="
EOF

chmod +x /opt/kektech/scripts/track-costs.sh
```

---

## 2. Performance Optimization

### 2.1 Enable Response Caching

**Cache AI responses for identical requests:**

```typescript
// lib/creature/cached-monitor.ts

import { redis } from '@/lib/redis';
import { createHash } from 'crypto';

export class CachedMarketQualityMonitor extends MarketQualityMonitor {
  private getCacheKey(market: Market): string {
    // Hash market content for cache key
    const content = `${market.title}|${market.description}|${market.resolution_criteria}`;
    return `analysis:${createHash('sha256').update(content).digest('hex')}`;
  }

  async analyzeNewMarket(market: Market): Promise<MarketQualityCheck> {
    const cacheKey = this.getCacheKey(market);

    // Check cache first
    const cached = await redis.get(cacheKey);
    if (cached) {
      console.log('Cache hit for market analysis');
      return JSON.parse(cached);
    }

    // Perform analysis
    const result = await super.analyzeNewMarket(market);

    // Cache for 24 hours
    await redis.setex(cacheKey, 86400, JSON.stringify(result));

    return result;
  }
}
```

**Performance improvement:**
- Cache hit: <10ms response time
- Cache miss: 3-5s response time
- Cache hit rate: ~40-60% (many similar markets)
- **Average speedup: 2-3x**

### 2.2 Parallel AI Processing

**Process multiple analyses simultaneously:**

```typescript
// lib/creature/parallel-processor.ts

export class ParallelMarketProcessor {
  private concurrencyLimit = 3;  // Process 3 markets at once

  async analyzeMarkets(markets: Market[]): Promise<MarketQualityCheck[]> {
    const results: MarketQualityCheck[] = [];

    // Process in batches
    for (let i = 0; i < markets.length; i += this.concurrencyLimit) {
      const batch = markets.slice(i, i + this.concurrencyLimit);

      // Analyze batch in parallel
      const batchResults = await Promise.all(
        batch.map(market => this.monitor.analyzeNewMarket(market))
      );

      results.push(...batchResults);
    }

    return results;
  }
}
```

**Performance improvement:**
- Sequential: 10 markets × 5s = 50 seconds
- Parallel (3x): 10 markets ÷ 3 × 5s = ~17 seconds
- **Speedup: 3x faster**

### 2.3 Lazy Loading for Background Tasks

**Don't block user requests for background AI tasks:**

```typescript
// app/api/markets/create/route.ts

export async function POST(req: Request) {
  const marketData = await req.json();

  // Create market immediately
  const market = await createMarket(marketData);

  // Queue AI analysis for background processing (don't await!)
  queueAnalysis(market.id).catch(err => {
    logger.error('Background analysis failed', { error: err, marketId: market.id });
  });

  // Return immediately to user
  return NextResponse.json({ market }, { status: 201 });
}

async function queueAnalysis(marketId: string) {
  // Add to Redis queue
  await redis.lpush('analysis_queue', marketId);

  // Background worker will process it
}
```

**Background worker:**

```typescript
// workers/analysis-worker.ts

async function processQueue() {
  while (true) {
    // Pop from queue (blocking)
    const marketId = await redis.brpop('analysis_queue', 30);

    if (marketId) {
      try {
        const market = await getMarket(marketId[1]);
        const analysis = await monitor.analyzeNewMarket(market);
        await saveAnalysis(marketId[1], analysis);
      } catch (error) {
        logger.error('Analysis failed', { error, marketId });
      }
    }
  }
}

// Start worker
processQueue();
```

**Performance improvement:**
- User sees market created instantly (< 100ms)
- Analysis happens in background (doesn't block user)
- **User-perceived latency: 50x improvement**

### 2.4 Connection Pooling

**Reuse database connections:**

```typescript
// lib/db.ts

import { Pool } from 'pg';

export const pool = new Pool({
  host: process.env.DB_HOST,
  port: 5432,
  user: process.env.DB_USER,
  password: process.env.DB_PASSWORD,
  database: process.env.DB_NAME,
  max: 20,  // Max connections in pool
  idleTimeoutMillis: 30000,
  connectionTimeoutMillis: 2000,
});

// Warm up pool on startup
pool.query('SELECT 1').catch(console.error);
```

**Performance improvement:**
- Without pool: 20-50ms per query (connection overhead)
- With pool: 1-5ms per query
- **Speedup: 4-10x for database operations**

### 2.5 Compress API Responses

**Enable compression in Next.js:**

```javascript
// next.config.js

module.exports = {
  compress: true,  // Enable gzip compression
  // ... other config
};
```

**Nginx compression (already in VPS_DEPLOYMENT_GUIDE.md):**

```nginx
gzip on;
gzip_vary on;
gzip_min_length 1024;
gzip_types text/plain text/css text/xml text/javascript application/json application/javascript;
```

**Performance improvement:**
- Uncompressed JSON response: 50 KB
- Compressed: 5 KB
- **Network transfer: 10x faster**

### 2.6 Use Server-Side Rendering (SSR) Strategically

**Static pages → Next.js Static Generation:**

```typescript
// app/page.tsx

// Static homepage (rebuilds on deploy)
export const dynamic = 'force-static';

export default function HomePage() {
  return <div>Welcome to KekTech</div>;
}
```

**Dynamic pages → Incremental Static Regeneration (ISR):**

```typescript
// app/markets/[id]/page.tsx

// Regenerate every 60 seconds
export const revalidate = 60;

export default async function MarketPage({ params }: { params: { id: string } }) {
  const market = await getMarket(params.id);
  return <MarketDetails market={market} />;
}
```

**Performance improvement:**
- Static: Served from CDN, <50ms globally
- SSR: Generated on-demand, 200-500ms
- **Speedup: 4-10x for static content**

---

## 3. Database Optimization

### 3.1 Add Strategic Indexes

**Identify missing indexes:**

```sql
-- Find slow queries
SELECT query, mean_exec_time, calls
FROM pg_stat_statements
ORDER BY mean_exec_time DESC
LIMIT 10;

-- Find missing indexes (tables with high seq_scan)
SELECT schemaname, tablename, seq_scan, idx_scan,
       seq_scan - idx_scan AS too_much_seq
FROM pg_stat_user_tables
WHERE seq_scan - idx_scan > 0
ORDER BY too_much_seq DESC
LIMIT 10;
```

**Add indexes:**

```sql
-- Common query: Get recent markets
CREATE INDEX CONCURRENTLY idx_markets_created_at_desc
ON markets(created_at DESC);

-- Common query: Filter by AI flagged
CREATE INDEX CONCURRENTLY idx_markets_flagged
ON markets(ai_flagged) WHERE ai_flagged = TRUE;

-- Common query: Search by title
CREATE INDEX CONCURRENTLY idx_markets_title_trgm
ON markets USING gin(title gin_trgm_ops);

-- Common query: Get analyses for market
CREATE INDEX CONCURRENTLY idx_ai_quality_market
ON ai_quality_checks(market_id);
```

**Performance improvement:**
- Without index: 500ms (full table scan)
- With index: 5ms (index lookup)
- **Speedup: 100x for indexed queries**

### 3.2 Optimize Queries

**❌ BAD: N+1 query problem**

```typescript
// Loads 1 + N queries (very slow!)
const markets = await pool.query('SELECT * FROM markets LIMIT 100');

for (const market of markets.rows) {
  // N additional queries!
  const analysis = await pool.query(
    'SELECT * FROM ai_quality_checks WHERE market_id = $1',
    [market.id]
  );
  market.analysis = analysis.rows[0];
}
```

**✅ GOOD: Single JOIN query**

```typescript
// Single query (fast!)
const result = await pool.query(`
  SELECT
    m.*,
    row_to_json(aq.*) as analysis
  FROM markets m
  LEFT JOIN ai_quality_checks aq ON aq.market_id = m.id
  LIMIT 100
`);

const markets = result.rows;
```

**Performance improvement:**
- N+1 queries: 100 × 5ms = 500ms
- Single JOIN: 20ms
- **Speedup: 25x**

### 3.3 Use Materialized Views

**For expensive aggregations:**

```sql
-- Create materialized view for market stats
CREATE MATERIALIZED VIEW market_stats AS
SELECT
  DATE(created_at) as date,
  COUNT(*) as total_markets,
  COUNT(*) FILTER (WHERE ai_flagged = TRUE) as flagged_markets,
  AVG(ai_quality_score) as avg_quality_score
FROM markets
GROUP BY DATE(created_at)
ORDER BY date DESC;

-- Create index on materialized view
CREATE INDEX ON market_stats(date);

-- Refresh every hour (via cron or manual)
REFRESH MATERIALIZED VIEW CONCURRENTLY market_stats;
```

**Query stats:**

```typescript
// Fast! Reads from pre-computed view
const stats = await pool.query('SELECT * FROM market_stats ORDER BY date DESC LIMIT 30');
```

**Performance improvement:**
- Live aggregation: 2-5 seconds
- Materialized view: 10ms
- **Speedup: 200-500x**

### 3.4 Vacuum and Analyze Regularly

```bash
# Add to crontab
crontab -e

# Vacuum every day at 2 AM
0 2 * * * docker exec kektech-postgres vacuumdb -U kektech_user -d kektech_db -z
```

**Performance improvement:**
- Prevents table bloat
- Keeps statistics up-to-date
- Maintains consistent query performance

---

## 4. AI/LLM Optimization

### 4.1 Model Selection by Task

**Match model to task complexity:**

```typescript
// lib/creature/adaptive-ai.ts

export class AdaptiveAI {
  selectModelForTask(task: AITask): string {
    // Complex tasks: Use best model
    if (task.type === 'fraud_detection') {
      return 'llama3.2:latest';
    }

    // Code analysis: Use specialized model
    if (task.type === 'code_review') {
      return 'codellama:7b';
    }

    // Simple tasks: Use fast model
    if (task.estimatedComplexity < 0.3) {
      return 'phi3:mini';
    }

    // Default
    return 'llama3.2:latest';
  }
}
```

### 4.2 Reduce Max Tokens

**Generate only what's needed:**

```typescript
// ❌ BAD: Generating 1000 tokens for simple task
await ollama.generate(prompt, { maxTokens: 1000 });

// ✅ GOOD: Limit tokens based on task
const maxTokensByTask = {
  market_analysis: 300,
  simple_question: 100,
  summarization: 150,
  fraud_check: 200,
};

await ollama.generate(prompt, {
  maxTokens: maxTokensByTask[taskType] || 300
});
```

**Performance improvement:**
- 1000 tokens: 8-10 seconds
- 300 tokens: 3-4 seconds
- **Speedup: 2-3x**

### 4.3 Batch Processing

**Process multiple requests together:**

```typescript
// lib/creature/batch-processor.ts

export class BatchProcessor {
  private queue: Array<{ market: Market; resolve: Function }> = [];
  private batchSize = 5;
  private batchTimeout = 2000; // 2 seconds

  async analyzeMarket(market: Market): Promise<MarketQualityCheck> {
    return new Promise((resolve) => {
      this.queue.push({ market, resolve });

      // Process batch when full or after timeout
      if (this.queue.length >= this.batchSize) {
        this.processBatch();
      } else if (this.queue.length === 1) {
        setTimeout(() => this.processBatch(), this.batchTimeout);
      }
    });
  }

  private async processBatch() {
    const batch = this.queue.splice(0, this.batchSize);
    if (batch.length === 0) return;

    // Build combined prompt for all markets
    const combinedPrompt = this.buildBatchPrompt(batch.map(b => b.market));

    // Single LLM call for entire batch
    const results = await ollama.generateJSON<MarketQualityCheck[]>(combinedPrompt);

    // Resolve all promises
    batch.forEach((item, index) => {
      item.resolve(results[index]);
    });
  }
}
```

**Performance improvement:**
- Individual requests: 5 markets × 4s = 20 seconds
- Batch processing: 1 × 6s = 6 seconds
- **Speedup: 3.3x**

### 4.4 Pre-load Models

**Keep models loaded in memory:**

```bash
# Create model warmup script
cat > /opt/kektech/scripts/warmup-models.sh << 'EOF'
#!/bin/bash

echo "Warming up AI models..."

# Pre-load primary model
docker exec kektech-ollama ollama run llama3.2 "OK" > /dev/null 2>&1 &

# Pre-load fast model
docker exec kektech-ollama ollama run phi3:mini "OK" > /dev/null 2>&1 &

wait

echo "✓ Models warmed up and ready"
EOF

chmod +x /opt/kektech/scripts/warmup-models.sh

# Run on startup
# Add to docker-compose.yml or systemd
```

**Performance improvement:**
- First request (cold): 10-15 seconds (loading model)
- Subsequent requests (warm): 3-5 seconds
- **Speedup: 2-3x for first request**

### 4.5 Implement Request Deduplication

**Don't process identical requests multiple times:**

```typescript
// lib/creature/dedup-monitor.ts

export class DedupMarketMonitor extends MarketQualityMonitor {
  private inFlightRequests = new Map<string, Promise<MarketQualityCheck>>();

  async analyzeNewMarket(market: Market): Promise<MarketQualityCheck> {
    const key = `market:${market.id}:${market.updated_at}`;

    // Check if already processing
    if (this.inFlightRequests.has(key)) {
      console.log('Dedup: Reusing in-flight request');
      return this.inFlightRequests.get(key)!;
    }

    // Start new request
    const promise = super.analyzeNewMarket(market);
    this.inFlightRequests.set(key, promise);

    // Clean up after completion
    promise.finally(() => {
      this.inFlightRequests.delete(key);
    });

    return promise;
  }
}
```

**Performance improvement:**
- Prevents duplicate work
- Reduces Ollama load
- **Savings: 10-30% fewer LLM calls**

---

## 5. Caching Strategy

### 5.1 Multi-Layer Cache

```
┌─────────────────────────────────────────┐
│         Cache Hierarchy                  │
├─────────────────────────────────────────┤
│                                          │
│  L1: Memory (Node.js)                   │
│      - Size: 50 MB                      │
│      - TTL: 5 minutes                   │
│      - Hit time: <1ms                   │
│                                          │
│  L2: Redis                              │
│      - Size: 512 MB                     │
│      - TTL: 1 hour                      │
│      - Hit time: 2-5ms                  │
│                                          │
│  L3: Database                           │
│      - Size: Unlimited                  │
│      - TTL: N/A                         │
│      - Hit time: 10-50ms                │
│                                          │
└─────────────────────────────────────────┘
```

**Implementation:**

```typescript
// lib/cache/multi-layer.ts

import LRU from 'lru-cache';

export class MultiLayerCache {
  private memoryCache = new LRU({
    max: 500,  // Max items
    maxSize: 50 * 1024 * 1024,  // 50 MB
    ttl: 5 * 60 * 1000,  // 5 minutes
    sizeCalculation: (value) => JSON.stringify(value).length,
  });

  async get<T>(key: string): Promise<T | null> {
    // L1: Memory cache
    const memCached = this.memoryCache.get(key);
    if (memCached) {
      console.log('L1 cache hit (memory)');
      return memCached as T;
    }

    // L2: Redis cache
    const redisCached = await redis.get(key);
    if (redisCached) {
      console.log('L2 cache hit (Redis)');
      const value = JSON.parse(redisCached) as T;

      // Promote to L1
      this.memoryCache.set(key, value);

      return value;
    }

    // L3: Database (caller handles)
    return null;
  }

  async set<T>(key: string, value: T, ttl: number = 3600): Promise<void> {
    // Set in both L1 and L2
    this.memoryCache.set(key, value);
    await redis.setex(key, ttl, JSON.stringify(value));
  }
}
```

**Performance improvement:**
- L1 hit (60%): <1ms
- L2 hit (30%): 2-5ms
- L3 miss (10%): 10-50ms
- **Average response: 3-5ms** (vs 20ms without cache)

### 5.2 Cache Warming

**Pre-populate cache with likely queries:**

```typescript
// workers/cache-warmer.ts

async function warmCache() {
  console.log('Warming cache...');

  // Cache recent markets
  const recentMarkets = await pool.query('SELECT * FROM markets ORDER BY created_at DESC LIMIT 100');
  for (const market of recentMarkets.rows) {
    await multiLayerCache.set(`market:${market.id}`, market, 3600);
  }

  // Cache popular analyses
  const popularAnalyses = await pool.query(`
    SELECT aq.*, m.id as market_id
    FROM ai_quality_checks aq
    JOIN markets m ON m.id = aq.market_id
    WHERE aq.checked_at > NOW() - INTERVAL '7 days'
    LIMIT 200
  `);
  for (const analysis of popularAnalyses.rows) {
    await multiLayerCache.set(`analysis:${analysis.market_id}`, analysis, 1800);
  }

  console.log('✓ Cache warmed');
}

// Run on startup and every hour
warmCache();
setInterval(warmCache, 3600000);
```

---

## 6. Resource Management

### 6.1 Memory Limits per Container

**Prevent any single container from using all memory:**

```yaml
# docker-compose.yml

services:
  nextjs:
    # ... existing config ...
    deploy:
      resources:
        limits:
          memory: 2G
        reservations:
          memory: 512M

  ollama:
    # ... existing config ...
    deploy:
      resources:
        limits:
          cpus: '3.0'
          memory: 4G
        reservations:
          memory: 2G

  postgres:
    # ... existing config ...
    deploy:
      resources:
        limits:
          memory: 1.5G
        reservations:
          memory: 512M

  redis:
    # ... existing config ...
    deploy:
      resources:
        limits:
          memory: 512M
        reservations:
          memory: 256M
```

### 6.2 CPU Pinning

**Dedicate CPU cores to critical services:**

```yaml
# docker-compose.yml

services:
  ollama:
    # ... existing config ...
    cpuset: "0,1,2"  # Use cores 0, 1, 2

  nextjs:
    # ... existing config ...
    cpuset: "3"  # Use core 3

  postgres:
    # ... existing config ...
    cpuset: "3"  # Share core 3 (low CPU usage)
```

### 6.3 Swap Configuration

**Optimize swap for AI workloads:**

```bash
# Increase swappiness for better memory management
echo "vm.swappiness=10" | sudo tee -a /etc/sysctl.conf
sudo sysctl -p

# Increase swap cache pressure
echo "vm.vfs_cache_pressure=50" | sudo tee -a /etc/sysctl.conf
sudo sysctl -p
```

---

## 7. Network Optimization

### 7.1 Enable HTTP/2

**Already configured in VPS_DEPLOYMENT_GUIDE.md:**

```nginx
# In nginx/nginx.conf
listen 443 ssl http2;  # HTTP/2 enabled
```

**Performance improvement:**
- HTTP/1.1: Multiple connections needed
- HTTP/2: Single multiplexed connection
- **Speedup: 30-50% faster page loads**

### 7.2 CDN for Static Assets

**Use Cloudflare (free):**

1. Sign up at cloudflare.com
2. Add your domain
3. Update nameservers at your registrar
4. Enable:
   - Auto Minify (JavaScript, CSS, HTML)
   - Brotli compression
   - Rocket Loader™
   - Caching level: Standard

**Performance improvement:**
- Origin server: 200-500ms (global average)
- Cloudflare CDN: 20-50ms
- **Speedup: 4-10x for static assets**

### 7.3 Prefetch DNS

```html
<!-- In app layout -->
<head>
  <link rel="dns-prefetch" href="//fonts.googleapis.com" />
  <link rel="dns-prefetch" href="//cdnjs.cloudflare.com" />
</head>
```

---

## 8. Monitoring & Metrics

### 8.1 Performance Metrics to Track

```typescript
// lib/monitoring/perf-metrics.ts

import { Histogram } from 'prom-client';

export const operationDuration = new Histogram({
  name: 'operation_duration_seconds',
  help: 'Operation duration',
  labelNames: ['operation'],
  buckets: [0.001, 0.01, 0.1, 0.5, 1, 2, 5],
});

// Usage
export async function trackPerformance<T>(
  operation: string,
  fn: () => Promise<T>
): Promise<T> {
  const timer = operationDuration.startTimer({ operation });
  try {
    return await fn();
  } finally {
    timer();
  }
}

// Example
const market = await trackPerformance('get_market', async () => {
  return pool.query('SELECT * FROM markets WHERE id = $1', [id]);
});
```

### 8.2 Cost per Request Tracking

```typescript
// lib/monitoring/cost-tracker.ts

export class CostTracker {
  async trackRequest(type: 'local' | 'cloud', tokens: number) {
    const cost = type === 'cloud' ? tokens * 0.00000025 : 0;  // $0.25 per 1M tokens

    await pool.query(
      'INSERT INTO cost_tracking (request_type, tokens, cost, timestamp) VALUES ($1, $2, $3, NOW())',
      [type, tokens, cost]
    );
  }

  async getMonthlyReport() {
    const result = await pool.query(`
      SELECT
        request_type,
        COUNT(*) as requests,
        SUM(tokens) as total_tokens,
        SUM(cost) as total_cost
      FROM cost_tracking
      WHERE timestamp > NOW() - INTERVAL '30 days'
      GROUP BY request_type
    `);

    return result.rows;
  }
}
```

---

## Performance Optimization Checklist

```
□ Database
  □ Add indexes for common queries
  □ Optimize N+1 query problems
  □ Enable connection pooling
  □ Create materialized views for aggregations
  □ Schedule regular VACUUM ANALYZE

□ Caching
  □ Implement Redis caching for AI responses
  □ Add memory cache (L1) layer
  □ Cache database query results
  □ Warm cache on startup

□ AI/LLM
  □ Use appropriate model for each task
  □ Reduce max tokens for simple tasks
  □ Implement request deduplication
  □ Pre-load models on startup
  □ Enable batch processing

□ Application
  □ Enable gzip compression
  □ Use SSR/ISR strategically
  □ Lazy load background tasks
  □ Parallelize independent operations

□ Network
  □ Enable HTTP/2
  □ Use CDN for static assets
  □ Optimize API payload sizes
  □ Implement rate limiting

□ Monitoring
  □ Track performance metrics
  □ Monitor resource usage
  □ Set up alerting for degradation
  □ Regular performance audits
```

---

## Cost Optimization Checklist

```
□ Infrastructure
  □ Right-size VPS based on actual usage
  □ Use smaller VPS for development
  □ Add swap instead of upgrading RAM
  □ Consolidate services if possible

□ AI/LLM
  □ Use local Ollama for 100% of requests
  □ Use smaller models for simple tasks
  □ Optimize prompts to reduce tokens
  □ Cache responses aggressively
  □ Implement deduplication

□ Storage
  □ Reduce backup retention period
  □ Clean old logs regularly
  □ Compress backups
  □ Use efficient data types in database

□ Monitoring
  □ Track costs per feature
  □ Identify expensive operations
  □ Optimize or eliminate costly queries
  □ Review monthly cost report
```

---

## Expected Results

**After implementing all optimizations:**

### Performance Improvements

| Metric | Before | After | Improvement |
|--------|--------|-------|-------------|
| AI response time (avg) | 5s | 2s | 2.5x faster |
| Database query time | 50ms | 5ms | 10x faster |
| Page load time | 2s | 500ms | 4x faster |
| Cache hit rate | 0% | 60% | ∞ |
| Concurrent users supported | 50 | 200 | 4x more |

### Cost Savings

| Item | Before | After | Savings |
|------|--------|-------|---------|
| VPS | $13/mo | $6.50/mo | $6.50/mo |
| Cloud API | $5/mo | $0/mo | $5/mo |
| **Total** | **$18/mo** | **$6.50/mo** | **$11.50/mo** |
| **Annual** | **$216/year** | **$78/year** | **$138/year** |

**ROI: 64% cost reduction, 2-10x performance improvement** 🚀
