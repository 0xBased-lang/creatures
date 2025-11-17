# Troubleshooting Playbook

**Production Issue Resolution Guide**

This playbook provides diagnostic procedures and solutions for common issues with the KekTech CREATURE AI system. Each issue includes symptoms, diagnosis commands, and step-by-step fixes.

## Table of Contents

1. [Quick Diagnosis](#1-quick-diagnosis)
2. [Application Issues](#2-application-issues)
3. [Database Issues](#3-database-issues)
4. [Ollama/AI Issues](#4-ollamaai-issues)
5. [Performance Issues](#5-performance-issues)
6. [Network Issues](#6-network-issues)
7. [Resource Issues](#7-resource-issues)
8. [Data Issues](#8-data-issues)
9. [Security Issues](#9-security-issues)
10. [Deployment Issues](#10-deployment-issues)

---

## 1. Quick Diagnosis

### 1.1 Fast Health Check

Run this immediately when something seems wrong:

```bash
#!/bin/bash
# Quick system check

echo "=== QUICK HEALTH CHECK ==="

# Check all containers
echo -e "\n1. Container Status:"
docker ps --format "table {{.Names}}\t{{.Status}}\t{{.Ports}}"

# Check health endpoint
echo -e "\n2. Application Health:"
curl -sf http://localhost:3000/api/health | jq . || echo "❌ Health check failed"

# Check disk
echo -e "\n3. Disk Space:"
df -h / | grep -v Filesystem

# Check memory
echo -e "\n4. Memory:"
free -h | grep -E "Mem|Swap"

# Check recent errors
echo -e "\n5. Recent Errors:"
docker logs kektech-app --tail 20 2>&1 | grep -i error || echo "No recent errors"

# Check Ollama
echo -e "\n6. Ollama Status:"
docker exec kektech-ollama ollama list 2>/dev/null | head -4 || echo "❌ Ollama not responding"
```

### 1.2 Decision Tree

```
Issue reported
  │
  ├─ Users can't access site
  │   └─> See §6.1 (Site Unreachable)
  │
  ├─ AI not responding
  │   └─> See §4.1 (Ollama Not Responding)
  │
  ├─ Slow responses
  │   └─> See §5.1 (Slow Response Times)
  │
  ├─ Database errors
  │   └─> See §3.1 (Database Connection Failed)
  │
  ├─ Server crashed
  │   └─> See §7.2 (Out of Memory)
  │
  └─ Data missing/corrupted
      └─> See §8.1 (Data Integrity Issues)
```

---

## 2. Application Issues

### 2.1 Application Won't Start

**Symptoms:**
- `docker ps` shows container exited
- `docker logs kektech-app` shows errors
- Health check fails

**Diagnosis:**

```bash
# Check container status
docker ps -a | grep kektech-app

# Check logs
docker logs kektech-app --tail 50

# Common error patterns to look for:
# - "ECONNREFUSED" → Database/Redis not ready
# - "MODULE_NOT_FOUND" → Missing dependencies
# - "EADDRINUSE" → Port already in use
# - "Cannot find module" → Build issue
```

**Solution 1: Database/Redis Not Ready**

```bash
# Wait for dependencies
echo "Waiting for database..."
until docker exec kektech-postgres pg_isready -U kektech_user; do
  sleep 2
done

echo "Waiting for Redis..."
until docker exec kektech-redis redis-cli ping | grep -q PONG; do
  sleep 2
done

# Restart application
docker compose restart nextjs

# Wait and check
sleep 10
docker logs kektech-app --tail 20
```

**Solution 2: Missing Dependencies**

```bash
# Rebuild container
docker compose build nextjs --no-cache
docker compose up -d nextjs

# Verify
docker logs kektech-app
```

**Solution 3: Port Conflict**

```bash
# Check what's using port 3000
sudo lsof -i :3000

# If another process:
# Kill it: sudo kill -9 <PID>
# Or change app port in docker-compose.yml

# Restart
docker compose restart nextjs
```

### 2.2 Application Crashes Repeatedly

**Symptoms:**
- Container restarts every few minutes
- `docker ps` shows "Restarting"
- Health check intermittently fails

**Diagnosis:**

```bash
# Watch restarts in real-time
watch -n 2 'docker ps | grep kektech-app'

# Check exit code
docker inspect kektech-app --format='{{.State.ExitCode}}'

# Common exit codes:
# 137 → Killed by OOM killer (see §7.2)
# 1   → Application error (check logs)
# 0   → Clean exit (should not restart)

# Check for memory issues
docker stats kektech-app --no-stream
```

**Solution: OOM Killer**

See §7.2 (Out of Memory)

**Solution: Application Error**

```bash
# Get detailed logs
docker logs kektech-app -f 2>&1 | tee /tmp/app-crash.log

# Wait for crash, then analyze /tmp/app-crash.log

# Common fixes:
# - Uncaught exception → Add error handling
# - Database timeout → Increase timeout in .env
# - Infinite loop → Check recent code changes
```

### 2.3 API Endpoints Returning 500 Errors

**Symptoms:**
- Specific API routes fail
- Logs show "Internal Server Error"
- Only affects certain endpoints

**Diagnosis:**

```bash
# Test specific endpoint
curl -v http://localhost:3000/api/ai/analyze-market \
  -H "Content-Type: application/json" \
  -d '{"marketId": "test"}'

# Check logs for stack trace
docker logs kektech-app | grep -A 20 "Error:"

# Common causes:
# - Ollama timeout → Check Ollama health
# - Database query error → Check PostgreSQL
# - Invalid input → Check request validation
```

**Solution 1: Ollama Timeout**

```bash
# Check Ollama
docker exec kektech-ollama ollama list

# Restart Ollama
docker compose restart ollama

# Increase timeout in code
# Edit .env or config:
# OLLAMA_TIMEOUT=120000  # 2 minutes
```

**Solution 2: Database Query Error**

```bash
# Check database logs
docker logs kektech-postgres | grep ERROR

# Test database connection
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c "SELECT 1;"

# If connection fails, see §3.1
```

---

## 3. Database Issues

### 3.1 Database Connection Failed

**Symptoms:**
- Application logs: "ECONNREFUSED postgres:5432"
- Health check shows database unhealthy
- Cannot query database

**Diagnosis:**

```bash
# Check if PostgreSQL is running
docker ps | grep postgres

# Check if ready
docker exec kektech-postgres pg_isready -U kektech_user

# Check logs
docker logs kektech-postgres --tail 50

# Test connection
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c "SELECT 1;"
```

**Solution 1: PostgreSQL Not Running**

```bash
# Start PostgreSQL
docker compose up -d postgres

# Wait for ready
echo "Waiting for PostgreSQL..."
until docker exec kektech-postgres pg_isready -U kektech_user; do
  echo "Waiting..."
  sleep 2
done

echo "✓ PostgreSQL is ready"

# Restart application
docker compose restart nextjs
```

**Solution 2: Connection Pool Exhausted**

```bash
# Check active connections
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c \
  "SELECT count(*) FROM pg_stat_activity WHERE datname='kektech_db';"

# Check max connections
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c \
  "SHOW max_connections;"

# If at limit, increase in docker-compose.yml:
# postgres:
#   command: postgres -c max_connections=200

# Or kill idle connections
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c \
  "SELECT pg_terminate_backend(pid) FROM pg_stat_activity
   WHERE state = 'idle' AND state_change < now() - interval '5 minutes';"
```

### 3.2 Database Queries Are Slow

**Symptoms:**
- API requests timeout
- Application logs show slow query warnings
- High database CPU usage

**Diagnosis:**

```bash
# Check current queries
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c \
  "SELECT pid, query_start, state, query
   FROM pg_stat_activity
   WHERE state != 'idle'
   ORDER BY query_start;"

# Check for locks
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c \
  "SELECT * FROM pg_locks WHERE NOT granted;"

# Check table stats
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c \
  "SELECT schemaname, tablename, seq_scan, idx_scan
   FROM pg_stat_user_tables
   ORDER BY seq_scan DESC LIMIT 10;"
```

**Solution: Missing Indexes**

```bash
# Add indexes for common queries
docker exec kektech-postgres psql -U kektech_user -d kektech_db << 'EOF'
-- Example: If querying markets by created_at often
CREATE INDEX CONCURRENTLY idx_markets_created_at ON markets(created_at DESC);

-- If filtering by ai_flagged
CREATE INDEX CONCURRENTLY idx_markets_ai_flagged ON markets(ai_flagged) WHERE ai_flagged = TRUE;

-- Check index usage after a while
SELECT schemaname, tablename, indexname, idx_scan
FROM pg_stat_user_indexes
ORDER BY idx_scan DESC;
EOF
```

**Solution: Analyze Tables**

```bash
# Update statistics
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c "ANALYZE;"

# Vacuum old data
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c "VACUUM ANALYZE;"
```

### 3.3 Database Corruption

**Symptoms:**
- PostgreSQL won't start
- Logs show "invalid page header"
- Data queries return unexpected results

**Diagnosis:**

```bash
# Check PostgreSQL logs for corruption messages
docker logs kektech-postgres | grep -i "corrupt\|invalid\|checksum"

# Check database integrity
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c \
  "SELECT datname, age(datfrozenxid) FROM pg_database;"
```

**Solution: Restore from Backup**

See DISASTER_RECOVERY_PLAN.md §3.2 (Database-Only Recovery)

```bash
# Quick steps:
# 1. Stop application
docker compose stop nextjs

# 2. Restore latest backup
LATEST_BACKUP=$(ls -t /backup/postgresql/full/*.sql.gz | head -1)
echo "Restoring from: $LATEST_BACKUP"

# 3. Drop and recreate database
docker exec kektech-postgres psql -U kektech_user -c "DROP DATABASE IF EXISTS kektech_db;"
docker exec kektech-postgres createdb -U kektech_user kektech_db

# 4. Restore data
gunzip -c "$LATEST_BACKUP" | docker exec -i kektech-postgres pg_restore -U kektech_user -d kektech_db

# 5. Restart application
docker compose start nextjs
```

---

## 4. Ollama/AI Issues

### 4.1 Ollama Not Responding

**Symptoms:**
- AI requests timeout
- `/api/ai/*` endpoints return 500
- Ollama container shows high CPU but no output

**Diagnosis:**

```bash
# Check if Ollama is running
docker ps | grep ollama

# Check if responsive
docker exec kektech-ollama ollama list

# Test generation
timeout 30s docker exec kektech-ollama ollama run llama3.2 "Say OK"

# Check resource usage
docker stats kektech-ollama --no-stream

# Check logs
docker logs kektech-ollama --tail 50
```

**Solution 1: Restart Ollama**

```bash
# Restart container
docker compose restart ollama

# Wait for startup (10-30 seconds)
sleep 15

# Test again
docker exec kektech-ollama ollama list

# If models missing, re-pull
docker exec kektech-ollama ollama pull llama3.2:latest
```

**Solution 2: Model Unloaded**

```bash
# Check loaded models
docker exec kektech-ollama ollama ps

# If no models loaded, trigger load
docker exec kektech-ollama ollama run llama3.2 "test"

# Models auto-load on first request
```

**Solution 3: OOM During Generation**

See §7.2 (Out of Memory)

### 4.2 AI Responses Are Wrong/Poor Quality

**Symptoms:**
- Responses don't make sense
- Wrong language/format
- Quality degraded suddenly

**Diagnosis:**

```bash
# Test with simple prompt
docker exec kektech-ollama ollama run llama3.2 << 'EOF'
Respond with ONLY the number 42, nothing else.
EOF

# Expected: "42"
# If wrong, model may be corrupted

# Check model list
docker exec kektech-ollama ollama list

# Check model hash hasn't changed
docker exec kektech-ollama ollama show llama3.2
```

**Solution: Re-download Model**

```bash
# Remove corrupted model
docker exec kektech-ollama ollama rm llama3.2:latest

# Re-download
docker exec kektech-ollama ollama pull llama3.2:latest

# This takes 10-20 minutes

# Test again
docker exec kektech-ollama ollama run llama3.2 "Say OK"
```

### 4.3 AI Responses Are Slow (>30s)

**Symptoms:**
- Requests take 30+ seconds
- Users complain about speed
- Ollama CPU is constantly high

**Diagnosis:**

```bash
# Time a generation
time docker exec kektech-ollama ollama run llama3.2 "Write a short poem about cats."

# Check concurrent requests
docker logs kektech-app | grep "ollama request" | tail -20

# Check model size
docker exec kektech-ollama ollama show llama3.2 | grep "parameter count"

# Check available RAM
free -h
```

**Solution 1: Switch to Faster Model**

```bash
# Download phi3 (smaller, faster)
docker exec kektech-ollama ollama pull phi3:mini

# Update .env
# OLLAMA_MODEL=phi3:mini

# Restart app
docker compose restart nextjs

# Test speed
time docker exec kektech-ollama ollama run phi3:mini "Say OK"
# Expected: 1-3 seconds
```

**Solution 2: Reduce Max Tokens**

```typescript
// In lib/creature/ollama-client.ts
// Reduce maxTokens for faster responses
const analysis = await ollamaClient.generate(prompt, {
  maxTokens: 256  // Down from 512
});
```

**Solution 3: Add Concurrency Limit**

```typescript
// In lib/creature/market-quality-monitor.ts
// Add semaphore to limit concurrent requests
private maxConcurrent = 2;
private currentRequests = 0;

async analyzeNewMarket(market: Market): Promise<MarketQualityCheck> {
  // Wait if too many concurrent requests
  while (this.currentRequests >= this.maxConcurrent) {
    await new Promise(resolve => setTimeout(resolve, 100));
  }

  this.currentRequests++;
  try {
    return await this._analyzeNewMarket(market);
  } finally {
    this.currentRequests--;
  }
}
```

---

## 5. Performance Issues

### 5.1 Slow Response Times

**Symptoms:**
- API requests take >5 seconds
- Users report slowness
- High response time in metrics

**Diagnosis:**

```bash
# Test API response time
time curl -sf http://localhost:3000/api/health

# Check system load
uptime
# Load average should be < number of CPU cores

# Check slow requests in logs
docker logs kektech-app | grep "duration" | awk '$NF > 5000' | tail -20

# Check for CPU/memory bottlenecks
htop
```

**Solution 1: Database Query Optimization**

See §3.2 (Database Queries Are Slow)

**Solution 2: Enable Caching**

```typescript
// Add Redis caching for AI responses
import { redis } from '@/lib/redis';

export class MarketQualityMonitor {
  async analyzeNewMarket(market: Market): Promise<MarketQualityCheck> {
    // Check cache first
    const cacheKey = `analysis:${market.id}:${market.updated_at}`;
    const cached = await redis.get(cacheKey);
    if (cached) {
      return JSON.parse(cached);
    }

    // Perform analysis
    const result = await this._analyzeNewMarket(market);

    // Cache for 1 hour
    await redis.setex(cacheKey, 3600, JSON.stringify(result));

    return result;
  }
}
```

**Solution 3: Add CDN**

```bash
# Use Cloudflare (free tier)
# 1. Create Cloudflare account
# 2. Add your domain
# 3. Update DNS nameservers
# 4. Enable "Auto Minify" and "Brotli" compression
# 5. Set cache rules for static assets

# Result: 50-90% faster page loads globally
```

### 5.2 High CPU Usage

**Symptoms:**
- `htop` shows CPU at 100%
- Server unresponsive
- Ollama container using all CPU

**Diagnosis:**

```bash
# Check which container is using CPU
docker stats --no-stream

# Check processes inside container
docker exec kektech-ollama ps aux | sort -rk 3 | head -10

# Check for runaway processes
top -bn1 | grep -E "ollama|node|postgres"
```

**Solution 1: Limit Ollama CPU**

```yaml
# In docker-compose.yml
services:
  ollama:
    # ... existing config ...
    deploy:
      resources:
        limits:
          cpus: '3.0'  # Limit to 3 CPU cores
          memory: 6G
```

```bash
# Restart with new limits
docker compose down ollama
docker compose up -d ollama
```

**Solution 2: Kill Stuck Process**

```bash
# If Ollama is stuck on a request
docker exec kektech-ollama pkill -f "ollama run"

# Restart Ollama
docker compose restart ollama
```

### 5.3 Memory Leak

**Symptoms:**
- Memory usage increases over time
- Eventually triggers OOM killer
- Restart temporarily fixes it

**Diagnosis:**

```bash
# Monitor memory over time
watch -n 60 'free -h && docker stats --no-stream'

# Check for memory leak in Node.js
docker exec kektech-app node -e "console.log(process.memoryUsage())"

# Check heap size
docker exec kektech-app node --expose-gc -e "
  global.gc();
  console.log(process.memoryUsage());
"
```

**Solution 1: Increase Swap**

```bash
# Add 4GB swap
sudo dd if=/dev/zero of=/swapfile bs=1G count=4
sudo chmod 600 /swapfile
sudo mkswap /swapfile
sudo swapon /swapfile

# Make permanent
echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab
```

**Solution 2: Restart Periodically**

```bash
# Add cron job to restart app daily at 3 AM
crontab -e

# Add:
# 0 3 * * * cd /opt/kektech && docker compose restart nextjs
```

**Solution 3: Fix Memory Leak in Code**

```typescript
// Common cause: Event listeners not cleaned up
// Bad:
ollama.on('response', handler);

// Good:
const cleanup = () => ollama.off('response', handler);
// Call cleanup() when done
```

---

## 6. Network Issues

### 6.1 Site Unreachable

**Symptoms:**
- Cannot access https://yourdomain.com
- Connection timeout
- ERR_CONNECTION_REFUSED

**Diagnosis:**

```bash
# Check if nginx is running
docker ps | grep nginx

# Check if nginx is listening
sudo netstat -tlnp | grep :80
sudo netstat -tlnp | grep :443

# Check from inside VPS
curl -I http://localhost

# Check from outside
# (run on your local machine)
curl -I http://your-vps-ip

# Check DNS
nslookup yourdomain.com

# Check firewall
sudo ufw status
```

**Solution 1: Nginx Not Running**

```bash
# Start nginx
docker compose up -d nginx

# Check logs
docker logs kektech-nginx

# Test config
docker exec kektech-nginx nginx -t
```

**Solution 2: Firewall Blocking**

```bash
# Allow HTTP/HTTPS
sudo ufw allow 80/tcp
sudo ufw allow 443/tcp

# Reload firewall
sudo ufw reload

# Verify
sudo ufw status
```

**Solution 3: DNS Not Propagated**

```bash
# Check DNS propagation
nslookup yourdomain.com 8.8.8.8

# If not pointing to your IP:
# 1. Go to your domain registrar
# 2. Update A record to point to your VPS IP
# 3. Wait 5-60 minutes for propagation

# In meantime, test with IP:
curl -I http://your-vps-ip
```

### 6.2 SSL Certificate Issues

**Symptoms:**
- Browser shows "Not Secure"
- SSL certificate expired
- ERR_CERT_DATE_INVALID

**Diagnosis:**

```bash
# Check certificate
echo | openssl s_client -servername yourdomain.com -connect yourdomain.com:443 2>/dev/null | \
  openssl x509 -noout -dates

# Check certbot
sudo certbot certificates

# Check nginx SSL config
docker exec kektech-nginx nginx -t
```

**Solution: Renew Certificate**

```bash
# Renew certificate
sudo certbot renew --force-renewal

# Copy to nginx directory
sudo cp /etc/letsencrypt/live/yourdomain.com/fullchain.pem /opt/kektech/nginx/ssl/live/yourdomain.com/
sudo cp /etc/letsencrypt/live/yourdomain.com/privkey.pem /opt/kektech/nginx/ssl/live/yourdomain.com/

# Reload nginx
docker compose restart nginx

# Verify
curl -I https://yourdomain.com
```

### 6.3 Rate Limiting Blocking Legitimate Users

**Symptoms:**
- Users report "429 Too Many Requests"
- Legitimate users blocked
- High error rate in metrics

**Diagnosis:**

```bash
# Check nginx logs for 429 errors
docker logs kektech-nginx | grep " 429 "

# Check rate limit stats
docker exec kektech-nginx cat /var/log/nginx/access.log | \
  awk '{print $1}' | sort | uniq -c | sort -rn | head -10

# Check if specific IPs are hammering
```

**Solution: Adjust Rate Limits**

```nginx
# In nginx/nginx.conf
# Increase rate limits
limit_req_zone $binary_remote_addr zone=api_limit:10m rate=20r/s;  # Was 10r/s
limit_req_zone $binary_remote_addr zone=general_limit:10m rate=200r/s;  # Was 100r/s

# Reload nginx
docker compose restart nginx
```

---

## 7. Resource Issues

### 7.1 Disk Full

**Symptoms:**
- "No space left on device" errors
- Containers crash
- Cannot write files

**Diagnosis:**

```bash
# Check disk usage
df -h

# Find largest directories
du -h / | sort -rh | head -20

# Check Docker disk usage
docker system df
```

**Solution: Emergency Cleanup**

```bash
# Clean Docker
docker system prune -af --volumes
# Frees: 5-15 GB typically

# Clean old logs
sudo find /var/log -name "*.log" -mtime +7 -delete
sudo find /var/log -name "*.gz" -mtime +14 -delete
sudo journalctl --vacuum-time=7d

# Clean old backups
sudo find /backup -name "*.sql.gz" -mtime +7 -delete

# Check space freed
df -h /
```

**Long-term Solution: Add Log Rotation**

```bash
# Create logrotate config
sudo cat > /etc/logrotate.d/kektech << 'EOF'
/var/log/kektech-ai/*.log {
    daily
    rotate 7
    compress
    delaycompress
    missingok
    notifempty
    create 0640 kektech kektech
}
EOF

# Test
sudo logrotate -f /etc/logrotate.d/kektech
```

### 7.2 Out of Memory

**Symptoms:**
- Kernel kills processes
- `dmesg` shows "Out of memory"
- Ollama container restarts
- Exit code 137

**Diagnosis:**

```bash
# Check memory
free -h

# Check OOM killer logs
dmesg | grep -i "killed process"

# Check which process was killed
dmesg | grep -A 5 "Out of memory"

# Monitor memory in real-time
watch -n 2 'free -h && docker stats --no-stream'
```

**Solution 1: Add Swap**

```bash
# Add 4GB swap (if not already present)
if [ ! -f /swapfile ]; then
  sudo dd if=/dev/zero of=/swapfile bs=1G count=4
  sudo chmod 600 /swapfile
  sudo mkswap /swapfile
  sudo swapon /swapfile
  echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab
fi

# Verify
free -h
```

**Solution 2: Reduce Ollama Memory**

```yaml
# In docker-compose.yml
services:
  ollama:
    # ... existing config ...
    deploy:
      resources:
        limits:
          memory: 4G  # Reduce from 6G
```

```bash
# Apply changes
docker compose down ollama
docker compose up -d ollama
```

**Solution 3: Use Smaller Model**

```bash
# Switch to phi3 (2GB instead of 4GB)
docker exec kektech-ollama ollama pull phi3:mini

# Update .env
# OLLAMA_MODEL=phi3:mini

# Restart
docker compose restart nextjs
```

### 7.3 Disk I/O Bottleneck

**Symptoms:**
- Very slow response times
- High `iowait` in `top`
- Database queries slow

**Diagnosis:**

```bash
# Check I/O wait
top
# Look for "wa" (I/O wait) > 30%

# Check disk I/O
iostat -x 2 5

# Check which process is doing I/O
iotop

# Check for SSD vs HDD
lsblk -d -o name,rota
# 0 = SSD, 1 = HDD
```

**Solution: Upgrade to SSD**

If on HDD, upgrade VPS to SSD plan. Otherwise:

```bash
# Optimize PostgreSQL for SSD
docker exec kektech-postgres psql -U postgres -c "ALTER SYSTEM SET random_page_cost = 1.1;"
docker exec kektech-postgres psql -U postgres -c "ALTER SYSTEM SET effective_io_concurrency = 200;"

# Restart PostgreSQL
docker compose restart postgres
```

---

## 8. Data Issues

### 8.1 Data Integrity Issues

**Symptoms:**
- Missing records
- Duplicate entries
- Orphaned records
- Inconsistent data

**Diagnosis:**

```bash
# Run integrity check
docker exec kektech-postgres psql -U kektech_user -d kektech_db << 'EOF'
-- Check for orphaned AI feedback
SELECT COUNT(*) as orphaned_feedback
FROM ai_feedback
WHERE market_id NOT IN (SELECT id FROM markets);

-- Check for NULL critical fields
SELECT COUNT(*) as null_titles FROM markets WHERE title IS NULL;
SELECT COUNT(*) as null_descriptions FROM markets WHERE description IS NULL;

-- Check for duplicates
SELECT title, COUNT(*) as count
FROM markets
GROUP BY title
HAVING COUNT(*) > 1;
EOF
```

**Solution: Clean Up Data**

```sql
-- Delete orphaned feedback
DELETE FROM ai_feedback
WHERE market_id NOT IN (SELECT id FROM markets);

-- Fix NULL titles (if any)
UPDATE markets
SET title = 'Untitled Market #' || id
WHERE title IS NULL;

-- Remove duplicates (keep newest)
DELETE FROM markets a
USING markets b
WHERE a.id < b.id
AND a.title = b.title;
```

### 8.2 Backup Restoration Failed

**Symptoms:**
- `pg_restore` errors
- Backup file corrupted
- Partial restoration

**Diagnosis:**

```bash
# Test backup integrity
BACKUP_FILE="/backup/postgresql/full/latest.sql.gz"

# Test gzip
gzip -t "$BACKUP_FILE"

# If OK, try restore to test DB
createdb test_restore
gunzip -c "$BACKUP_FILE" | pg_restore -d test_restore 2>&1 | tee /tmp/restore-errors.log

# Check errors
cat /tmp/restore-errors.log | grep ERROR
```

**Solution: Use Earlier Backup**

```bash
# List available backups
ls -lht /backup/postgresql/full/

# Try restore from earlier backup
BACKUP_FILE=$(ls -t /backup/postgresql/full/*.sql.gz | sed -n '2p')  # Second newest
echo "Trying: $BACKUP_FILE"

# Restore
gunzip -c "$BACKUP_FILE" | docker exec -i kektech-postgres pg_restore -U kektech_user -d kektech_db
```

---

## 9. Security Issues

### 9.1 Suspicious Activity Detected

**Symptoms:**
- Unusual traffic patterns
- High request rate from unknown IPs
- Alerts from monitoring

**Diagnosis:**

```bash
# Check top requesting IPs
docker logs kektech-nginx | \
  awk '{print $1}' | sort | uniq -c | sort -rn | head -20

# Check recent POST requests
docker logs kektech-nginx | grep "POST" | tail -50

# Check for SQL injection attempts
docker logs kektech-nginx | grep -E "UNION|SELECT|DROP|INSERT" | tail -20

# Check for suspicious user agents
docker logs kektech-nginx | grep -i -E "bot|crawler|scanner" | tail -20
```

**Solution: Block Suspicious IPs**

```bash
# Block specific IP
sudo ufw deny from 1.2.3.4

# Or use fail2ban
sudo apt install fail2ban

# Configure fail2ban
sudo cat > /etc/fail2ban/jail.local << 'EOF'
[nginx-req-limit]
enabled = true
filter = nginx-req-limit
action = iptables-multiport[name=ReqLimit, port="http,https", protocol=tcp]
logpath = /var/log/nginx/access.log
findtime = 60
bantime = 3600
maxretry = 20
EOF

sudo systemctl restart fail2ban
```

### 9.2 API Key Compromised

**Symptoms:**
- Unexpected API usage
- Requests from unknown IPs with valid API key
- Unusual pattern in logs

**Diagnosis:**

```bash
# Check API key usage
docker logs kektech-app | grep "API key used" | tail -100

# Check unique IPs using API
docker logs kektech-nginx | grep "/api/" | awk '{print $1}' | sort -u
```

**Solution: Rotate API Keys**

```bash
# Generate new API key
NEW_API_KEY=$(openssl rand -hex 32)

# Update .env
sed -i "s/API_KEY=.*/API_KEY=$NEW_API_KEY/" /opt/kektech/.env

# Restart application
docker compose restart nextjs

# Notify users of new API key
echo "New API key: $NEW_API_KEY"
```

---

## 10. Deployment Issues

### 10.1 Deployment Failed

**Symptoms:**
- `docker compose build` fails
- Container won't start after deployment
- New version crashes

**Diagnosis:**

```bash
# Check build logs
docker compose build nextjs 2>&1 | tee /tmp/build.log

# Check for errors
grep -i error /tmp/build.log

# Common errors:
# - "MODULE_NOT_FOUND" → Dependencies issue
# - "TypeScript error" → Type checking failed
# - "ENOSPC" → Disk full
```

**Solution: Rollback**

See DISASTER_RECOVERY_PLAN.md §4.1

```bash
# Quick rollback
cd /opt/kektech
./scripts/rollback.sh

# Or manual:
# Switch nginx to old version
sed -i 's/nextjs-green/nextjs-blue/g' nginx/nginx.conf
docker compose restart nginx
```

### 10.2 Migration Failed

**Symptoms:**
- Database migration errors
- Application won't start after migration
- Data missing after migration

**Diagnosis:**

```bash
# Check migration status
docker exec kektech-postgres psql -U kektech_user -d kektech_db -c \
  "SELECT * FROM schema_migrations ORDER BY id DESC LIMIT 5;"

# Check migration logs
docker logs kektech-app | grep -i migration
```

**Solution: Rollback Migration**

```bash
# Using migration system (if implemented)
npm run db:rollback

# Or manual SQL:
docker exec kektech-postgres psql -U kektech_user -d kektech_db << 'EOF'
-- Example: Rollback "add_ai_fields" migration
ALTER TABLE markets DROP COLUMN IF EXISTS ai_quality_score;
ALTER TABLE markets DROP COLUMN IF EXISTS ai_flagged;

-- Update migration version
DELETE FROM schema_migrations WHERE id = 2;
EOF

# Restart application
docker compose restart nextjs
```

---

## Quick Reference Commands

```bash
# === EMERGENCY COMMANDS ===

# Restart everything
cd /opt/kektech && docker compose restart

# Rollback deployment
cd /opt/kektech && ./scripts/rollback.sh

# Restore database
gunzip -c /backup/postgresql/full/$(ls -t /backup/postgresql/full/*.sql.gz | head -1) | \
  docker exec -i kektech-postgres pg_restore -U kektech_user -d kektech_db

# Free disk space FAST
docker system prune -af

# Check if services are healthy
docker ps && curl http://localhost:3000/api/health

# === DIAGNOSTIC COMMANDS ===

# Watch containers
watch -n 2 'docker ps --format "table {{.Names}}\t{{.Status}}"'

# Follow app logs
docker logs kektech-app -f

# Check resource usage
htop

# Check disk
df -h

# Check memory
free -h

# === COMMON FIXES ===

# Restart Ollama (AI not responding)
docker compose restart ollama

# Restart app (API errors)
docker compose restart nextjs

# Restart database (connection errors)
docker compose restart postgres

# Add swap (OOM errors)
sudo dd if=/dev/zero of=/swapfile bs=1G count=4 && \
sudo chmod 600 /swapfile && \
sudo mkswap /swapfile && \
sudo swapon /swapfile
```

---

## When All Else Fails

```bash
# Nuclear option: Full restart
cd /opt/kektech
docker compose down
sleep 5
docker compose up -d

# Wait 30 seconds
sleep 30

# Check health
curl http://localhost:3000/api/health | jq

# If still broken: Restore from backup
# See DISASTER_RECOVERY_PLAN.md §3.1
```

---

## Getting Help

If this playbook doesn't solve your issue:

1. **Gather diagnostic info:**
   ```bash
   # Create diagnostic bundle
   mkdir /tmp/kektech-diagnostics
   docker ps > /tmp/kektech-diagnostics/containers.txt
   docker logs kektech-app --tail 200 > /tmp/kektech-diagnostics/app.log
   docker logs kektech-ollama --tail 200 > /tmp/kektech-diagnostics/ollama.log
   docker logs kektech-postgres --tail 200 > /tmp/kektech-diagnostics/postgres.log
   free -h > /tmp/kektech-diagnostics/memory.txt
   df -h > /tmp/kektech-diagnostics/disk.txt
   tar -czf /tmp/kektech-diagnostics.tar.gz /tmp/kektech-diagnostics/
   ```

2. **Post in Discord** with:
   - Description of issue
   - What you tried
   - Diagnostics bundle

3. **GitHub Issue** at https://github.com/0xBased-lang/kektechV0.69/issues

Remember: **Always have a recent backup before making major changes!**
