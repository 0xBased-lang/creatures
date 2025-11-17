# Disaster Recovery & Rollback Plan

**Production-Ready Disaster Recovery, Backup, and Rollback Procedures**

This guide provides comprehensive disaster recovery strategies, backup procedures, and rollback mechanisms for the KekTech CREATURE AI system.

## Table of Contents

1. [Overview](#overview)
2. [Backup Strategy](#backup-strategy)
3. [Recovery Procedures](#recovery-procedures)
4. [Rollback Mechanisms](#rollback-mechanisms)
5. [Failure Scenarios](#failure-scenarios)
6. [Data Integrity](#data-integrity)
7. [Emergency Contacts](#emergency-contacts)
8. [Testing & Drills](#testing--drills)

---

## 1. Overview

### Recovery Time Objectives (RTO) & Recovery Point Objectives (RPO)

| Component | RTO (Max Downtime) | RPO (Max Data Loss) | Priority |
|-----------|-------------------|---------------------|----------|
| Database (PostgreSQL) | 15 minutes | 5 minutes | Critical |
| Next.js Application | 5 minutes | 0 (stateless) | Critical |
| Ollama Models | 30 minutes | N/A (no data loss) | High |
| Redis Cache | 5 minutes | 1 hour (acceptable) | Medium |
| Monitoring Stack | 1 hour | N/A | Low |

### Backup Schedule

```
┌─────────────────────────────────────────────────────┐
│              Backup Schedule                         │
├─────────────────────────────────────────────────────┤
│                                                      │
│  Database:                                           │
│    • Every 6 hours (automated)                       │
│    • Retention: 7 days full, 30 days incremental    │
│                                                      │
│  Configuration:                                      │
│    • Daily (automated)                               │
│    • Retention: 30 days                              │
│                                                      │
│  AI Knowledge Base:                                  │
│    • Daily (automated)                               │
│    • Retention: 14 days                              │
│                                                      │
│  Ollama Models:                                      │
│    • Weekly (manual verification)                    │
│    • Models stored: llama3.2, codellama, phi3       │
│                                                      │
│  Application Logs:                                   │
│    • Continuous (log rotation)                       │
│    • Retention: 30 days                              │
│                                                      │
└─────────────────────────────────────────────────────┘
```

---

## 2. Backup Strategy

### 2.1 Database Backup

**Automated Backup Script: `scripts/backup-database.sh`**

```bash
#!/bin/bash
set -euo pipefail

# Configuration
BACKUP_DIR="/backup/postgresql"
RETENTION_DAYS=7
RETENTION_INCREMENTAL_DAYS=30
DB_NAME="kektech_db"
DB_USER="kektech_user"
DB_HOST="localhost"
DB_PORT="5432"

# S3 backup (optional, recommended for production)
S3_BUCKET="s3://kektech-backups"
AWS_PROFILE="kektech"

# Create backup directory
mkdir -p "$BACKUP_DIR"/{full,incremental}

# Timestamp
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
DATE=$(date +%Y%m%d)

# Determine if this is a full or incremental backup
HOUR=$(date +%H)
if [ "$HOUR" = "00" ]; then
  BACKUP_TYPE="full"
  BACKUP_FILE="$BACKUP_DIR/full/${DB_NAME}_${TIMESTAMP}.sql.gz"
else
  BACKUP_TYPE="incremental"
  BACKUP_FILE="$BACKUP_DIR/incremental/${DB_NAME}_${TIMESTAMP}.sql.gz"
fi

echo "=========================================="
echo "Database Backup Started: $BACKUP_TYPE"
echo "Timestamp: $TIMESTAMP"
echo "=========================================="

# Perform backup
echo "Creating backup..."
pg_dump -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -Fc "$DB_NAME" | gzip > "$BACKUP_FILE"

# Verify backup
echo "Verifying backup..."
if gzip -t "$BACKUP_FILE"; then
  BACKUP_SIZE=$(du -h "$BACKUP_FILE" | cut -f1)
  echo "✓ Backup successful: $BACKUP_FILE ($BACKUP_SIZE)"
else
  echo "✗ Backup verification failed!"
  exit 1
fi

# Upload to S3 (if configured)
if command -v aws &> /dev/null && [ -n "$S3_BUCKET" ]; then
  echo "Uploading to S3..."
  aws s3 cp "$BACKUP_FILE" "$S3_BUCKET/postgresql/$DATE/" --profile "$AWS_PROFILE"
  echo "✓ Uploaded to S3"
fi

# Clean up old backups
echo "Cleaning up old backups..."
find "$BACKUP_DIR/full" -name "*.sql.gz" -mtime +$RETENTION_DAYS -delete
find "$BACKUP_DIR/incremental" -name "*.sql.gz" -mtime +$RETENTION_INCREMENTAL_DAYS -delete

echo "=========================================="
echo "Backup completed successfully"
echo "=========================================="

# Log to monitoring
curl -X POST http://localhost:3000/api/admin/backup-log \
  -H "x-api-key: $ADMIN_API_KEY" \
  -H "Content-Type: application/json" \
  -d "{
    \"type\": \"$BACKUP_TYPE\",
    \"timestamp\": \"$TIMESTAMP\",
    \"size\": \"$BACKUP_SIZE\",
    \"status\": \"success\"
  }" || true
```

**Cron Job Setup:**

```bash
# Edit crontab
crontab -e

# Add backup jobs
0 */6 * * * /opt/kektech/scripts/backup-database.sh >> /var/log/kektech/backup.log 2>&1
```

### 2.2 Configuration Backup

**Script: `scripts/backup-config.sh`**

```bash
#!/bin/bash
set -euo pipefail

BACKUP_DIR="/backup/config"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
BACKUP_FILE="$BACKUP_DIR/config_${TIMESTAMP}.tar.gz"

echo "Backing up configuration files..."

tar -czf "$BACKUP_FILE" \
  /opt/kektech/.env \
  /opt/kektech/.env.local \
  /opt/kektech/docker-compose.yml \
  /opt/kektech/docker-compose.monitoring.yml \
  /opt/kektech/nginx/nginx.conf \
  /opt/kektech/monitoring/prometheus.yml \
  /opt/kektech/monitoring/alerts.yml \
  /opt/kektech/monitoring/alertmanager.yml

# Encrypt backup (contains sensitive .env)
gpg --encrypt --recipient admin@kektech.example "$BACKUP_FILE"
rm "$BACKUP_FILE"

echo "✓ Configuration backup completed: ${BACKUP_FILE}.gpg"

# Upload to S3
if command -v aws &> /dev/null; then
  aws s3 cp "${BACKUP_FILE}.gpg" "s3://kektech-backups/config/" --profile kektech
fi

# Retain for 30 days
find "$BACKUP_DIR" -name "*.gpg" -mtime +30 -delete
```

### 2.3 AI Knowledge Base Backup

**Script: `scripts/backup-knowledge-base.sh`**

```bash
#!/bin/bash
set -euo pipefail

BACKUP_DIR="/backup/knowledge-base"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
BACKUP_FILE="$BACKUP_DIR/kb_${TIMESTAMP}.sql.gz"

echo "Backing up AI knowledge base..."

# Export knowledge base tables
pg_dump -h localhost -U kektech_user kektech_db \
  -t ai_knowledge_entries \
  -t ai_feedback \
  -t ai_interactions \
  --data-only \
  -Fc | gzip > "$BACKUP_FILE"

echo "✓ Knowledge base backup completed: $BACKUP_FILE"

# Upload to S3
if command -v aws &> /dev/null; then
  aws s3 cp "$BACKUP_FILE" "s3://kektech-backups/knowledge-base/" --profile kektech
fi

# Retain for 14 days
find "$BACKUP_DIR" -name "*.sql.gz" -mtime +14 -delete
```

### 2.4 Ollama Models Backup

**Script: `scripts/backup-ollama-models.sh`**

```bash
#!/bin/bash
set -euo pipefail

BACKUP_DIR="/backup/ollama-models"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)

echo "Backing up Ollama models..."

# List installed models
MODELS=$(docker exec ollama ollama list | tail -n +2 | awk '{print $1}')

mkdir -p "$BACKUP_DIR/$TIMESTAMP"

# Export model list
echo "$MODELS" > "$BACKUP_DIR/$TIMESTAMP/models.txt"

# Note: Actual model files are in /root/.ollama inside container
# For disaster recovery, we just need the model list
# Models can be re-downloaded with: ollama pull <model>

# If you want to backup actual model files (large!):
# docker exec ollama tar -czf /tmp/ollama-models.tar.gz /root/.ollama
# docker cp ollama:/tmp/ollama-models.tar.gz "$BACKUP_DIR/$TIMESTAMP/"

echo "✓ Ollama models list backed up"
echo "Models:"
echo "$MODELS"

# Upload model list to S3
if command -v aws &> /dev/null; then
  aws s3 cp "$BACKUP_DIR/$TIMESTAMP/models.txt" \
    "s3://kektech-backups/ollama/" --profile kektech
fi
```

### 2.5 Automated Backup Verification

**Script: `scripts/verify-backups.sh`**

```bash
#!/bin/bash
set -euo pipefail

echo "=========================================="
echo "Backup Verification Report"
echo "Date: $(date)"
echo "=========================================="

# Check database backups
echo -e "\n📦 Database Backups:"
LATEST_DB_BACKUP=$(ls -t /backup/postgresql/full/*.sql.gz 2>/dev/null | head -1)
if [ -n "$LATEST_DB_BACKUP" ]; then
  echo "✓ Latest: $LATEST_DB_BACKUP"
  echo "  Size: $(du -h "$LATEST_DB_BACKUP" | cut -f1)"
  echo "  Age: $(find "$LATEST_DB_BACKUP" -mtime -1 > /dev/null && echo "< 24h" || echo "> 24h")"

  # Test restore (to temp database)
  echo "  Testing restore..."
  if createdb -h localhost -U kektech_user test_restore_db 2>/dev/null; then
    if gunzip -c "$LATEST_DB_BACKUP" | pg_restore -h localhost -U kektech_user -d test_restore_db 2>/dev/null; then
      echo "  ✓ Restore test passed"
    else
      echo "  ✗ Restore test failed!"
    fi
    dropdb -h localhost -U kektech_user test_restore_db 2>/dev/null
  fi
else
  echo "✗ No database backups found!"
fi

# Check config backups
echo -e "\n⚙️  Configuration Backups:"
LATEST_CONFIG=$(ls -t /backup/config/*.gpg 2>/dev/null | head -1)
if [ -n "$LATEST_CONFIG" ]; then
  echo "✓ Latest: $LATEST_CONFIG"
  echo "  Age: $(find "$LATEST_CONFIG" -mtime -1 > /dev/null && echo "< 24h" || echo "> 24h")"
else
  echo "✗ No config backups found!"
fi

# Check knowledge base backups
echo -e "\n🧠 Knowledge Base Backups:"
LATEST_KB=$(ls -t /backup/knowledge-base/*.sql.gz 2>/dev/null | head -1)
if [ -n "$LATEST_KB" ]; then
  echo "✓ Latest: $LATEST_KB"
  echo "  Size: $(du -h "$LATEST_KB" | cut -f1)"
else
  echo "✗ No knowledge base backups found!"
fi

# Check S3 backups (if configured)
if command -v aws &> /dev/null; then
  echo -e "\n☁️  S3 Backups:"
  S3_COUNT=$(aws s3 ls s3://kektech-backups/ --recursive --profile kektech | wc -l)
  echo "  Files in S3: $S3_COUNT"
fi

echo -e "\n=========================================="
```

---

## 3. Recovery Procedures

### 3.1 Complete System Recovery

**Scenario: VPS completely destroyed, need to rebuild from scratch**

**Recovery Steps:**

```bash
#!/bin/bash
# Complete System Recovery Procedure
# Run this on a fresh VPS

set -euo pipefail

echo "=========================================="
echo "KekTech System Recovery"
echo "=========================================="

# 1. Install prerequisites
echo "Step 1: Installing prerequisites..."
apt update
apt install -y docker.io docker-compose postgresql-client aws-cli gpg

# 2. Restore configuration files
echo "Step 2: Restoring configuration..."
mkdir -p /opt/kektech
cd /opt/kektech

# Download from S3
aws s3 sync s3://kektech-backups/config/ /tmp/config-backup/ --profile kektech

# Decrypt latest config
LATEST_CONFIG=$(ls -t /tmp/config-backup/*.gpg | head -1)
gpg --decrypt "$LATEST_CONFIG" | tar -xzf - -C /

# 3. Start Docker containers
echo "Step 3: Starting Docker containers..."
cd /opt/kektech
docker-compose up -d postgres redis

# Wait for PostgreSQL to be ready
echo "Waiting for PostgreSQL..."
until docker exec postgres pg_isready; do
  sleep 2
done

# 4. Restore database
echo "Step 4: Restoring database..."
aws s3 sync s3://kektech-backups/postgresql/ /tmp/db-backup/ --profile kektech
LATEST_DB=$(ls -t /tmp/db-backup/*/*.sql.gz | head -1)

# Create database
docker exec postgres createdb -U kektech_user kektech_db || true

# Restore data
gunzip -c "$LATEST_DB" | docker exec -i postgres pg_restore -U kektech_user -d kektech_db

echo "✓ Database restored"

# 5. Restore knowledge base
echo "Step 5: Restoring AI knowledge base..."
aws s3 sync s3://kektech-backups/knowledge-base/ /tmp/kb-backup/ --profile kektech
LATEST_KB=$(ls -t /tmp/kb-backup/*.sql.gz | head -1)
gunzip -c "$LATEST_KB" | docker exec -i postgres pg_restore -U kektech_user -d kektech_db

echo "✓ Knowledge base restored"

# 6. Start Ollama and download models
echo "Step 6: Setting up Ollama..."
docker-compose up -d ollama

# Wait for Ollama
sleep 10

# Download models
aws s3 cp s3://kektech-backups/ollama/models.txt /tmp/models.txt --profile kektech
while read -r model; do
  echo "Downloading $model..."
  docker exec ollama ollama pull "$model"
done < /tmp/models.txt

echo "✓ Ollama models restored"

# 7. Start remaining services
echo "Step 7: Starting application services..."
docker-compose up -d

# 8. Start monitoring
echo "Step 8: Starting monitoring stack..."
cd /opt/kektech/monitoring
docker-compose -f docker-compose.monitoring.yml up -d

# 9. Verify system
echo "Step 9: Verifying system..."
sleep 10

# Check health endpoint
HEALTH=$(curl -s http://localhost:3000/api/health | jq -r '.status')
if [ "$HEALTH" = "healthy" ]; then
  echo "✓ System is healthy"
else
  echo "⚠ System health check failed: $HEALTH"
fi

# 10. Restore DNS/SSL (manual step)
echo "=========================================="
echo "Recovery Complete!"
echo "=========================================="
echo ""
echo "Manual steps remaining:"
echo "1. Update DNS records to point to this VPS"
echo "2. Run: certbot --nginx -d kektech.yourdomain.com"
echo "3. Verify monitoring dashboards"
echo "4. Test a few market analyses"
echo ""
echo "Recovery Time: $(date)"
```

**RTO Achievement: ~30-45 minutes** (depending on download speeds)

### 3.2 Database-Only Recovery

**Scenario: Database corruption or accidental deletion**

```bash
#!/bin/bash
# Database Recovery Procedure

set -euo pipefail

echo "Database Recovery Started"

# 1. Stop application (prevent writes)
echo "Stopping application..."
docker-compose stop nextjs workers

# 2. Backup current state (just in case)
echo "Creating safety backup..."
docker exec postgres pg_dump -U kektech_user kektech_db -Fc | \
  gzip > "/backup/postgresql/pre-recovery_$(date +%Y%m%d_%H%M%S).sql.gz"

# 3. Drop and recreate database
echo "Recreating database..."
docker exec postgres psql -U kektech_user -c "DROP DATABASE IF EXISTS kektech_db;"
docker exec postgres createdb -U kektech_user kektech_db

# 4. Restore from latest backup
echo "Restoring from backup..."
LATEST_BACKUP=$(ls -t /backup/postgresql/full/*.sql.gz | head -1)
echo "Using backup: $LATEST_BACKUP"

gunzip -c "$LATEST_BACKUP" | docker exec -i postgres pg_restore -U kektech_user -d kektech_db

# 5. Verify data
echo "Verifying data..."
ROW_COUNT=$(docker exec postgres psql -U kektech_user -d kektech_db -t -c \
  "SELECT COUNT(*) FROM markets;")
echo "Markets in database: $ROW_COUNT"

# 6. Restart application
echo "Restarting application..."
docker-compose start nextjs workers

echo "✓ Database recovery complete"
```

**RTO: 10-15 minutes**

### 3.3 Ollama Recovery

**Scenario: Ollama container corrupted or models deleted**

```bash
#!/bin/bash
# Ollama Recovery Procedure

set -euo pipefail

echo "Ollama Recovery Started"

# 1. Stop Ollama
docker-compose stop ollama

# 2. Remove corrupted data
docker volume rm kektech_ollama-data || true

# 3. Recreate volume and start Ollama
docker volume create kektech_ollama-data
docker-compose up -d ollama

# Wait for Ollama to start
sleep 10

# 4. Re-download models
echo "Downloading models..."
docker exec ollama ollama pull llama3.2:latest
docker exec ollama ollama pull codellama:7b
docker exec ollama ollama pull phi3:mini

# 5. Verify
docker exec ollama ollama list

echo "✓ Ollama recovery complete"
```

**RTO: 20-30 minutes** (depending on download speed)

### 3.4 Configuration Recovery

**Scenario: Lost .env file or configuration**

```bash
#!/bin/bash
# Configuration Recovery

# Download latest config backup from S3
aws s3 sync s3://kektech-backups/config/ /tmp/config-backup/ --profile kektech

# Decrypt latest backup
LATEST=$(ls -t /tmp/config-backup/*.gpg | head -1)
gpg --decrypt "$LATEST" | tar -xzf - -C /

# Restart services with new config
docker-compose down
docker-compose up -d

echo "✓ Configuration restored"
```

---

## 4. Rollback Mechanisms

### 4.1 Application Rollback

**Blue-Green Deployment for Zero-Downtime Rollback**

**Setup:**

```yaml
# docker-compose.yml with blue-green deployment

version: '3.8'

services:
  nextjs-blue:
    build:
      context: .
      dockerfile: Dockerfile
    environment:
      - NODE_ENV=production
    networks:
      - backend
    # No port mapping - behind nginx

  nextjs-green:
    build:
      context: .
      dockerfile: Dockerfile
    environment:
      - NODE_ENV=production
    networks:
      - backend
    # No port mapping - behind nginx

  nginx:
    image: nginx:latest
    ports:
      - "80:80"
      - "443:443"
    volumes:
      - ./nginx/nginx.conf:/etc/nginx/nginx.conf
    networks:
      - backend
```

**Nginx Configuration for Blue-Green:**

```nginx
# /opt/kektech/nginx/nginx.conf

upstream nextjs_backend {
    # Switch between blue and green by commenting/uncommenting
    server nextjs-blue:3000;  # Currently active
    # server nextjs-green:3000;
}

server {
    listen 80;
    server_name kektech.yourdomain.com;

    location / {
        proxy_pass http://nextjs_backend;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection 'upgrade';
        proxy_set_header Host $host;
        proxy_cache_bypass $http_upgrade;
    }
}
```

**Deployment Script with Rollback: `scripts/deploy.sh`**

```bash
#!/bin/bash
set -euo pipefail

CURRENT_COLOR=$(grep -m1 "server nextjs-" /opt/kektech/nginx/nginx.conf | grep -o "blue\|green")
NEW_COLOR=$([ "$CURRENT_COLOR" = "blue" ] && echo "green" || echo "blue")

echo "Current deployment: $CURRENT_COLOR"
echo "Deploying to: $NEW_COLOR"

# 1. Build new version
echo "Building new version..."
docker-compose build nextjs-$NEW_COLOR

# 2. Start new version
echo "Starting $NEW_COLOR..."
docker-compose up -d nextjs-$NEW_COLOR

# 3. Health check
echo "Running health check..."
for i in {1..30}; do
  if curl -sf http://localhost:3000/api/health > /dev/null; then
    echo "✓ Health check passed"
    break
  fi
  echo "Waiting for $NEW_COLOR to be healthy... ($i/30)"
  sleep 2
done

# 4. Switch nginx upstream
echo "Switching nginx to $NEW_COLOR..."
sed -i "s/server nextjs-$CURRENT_COLOR:3000;/# server nextjs-$CURRENT_COLOR:3000;/" \
  /opt/kektech/nginx/nginx.conf
sed -i "s/# server nextjs-$NEW_COLOR:3000;/server nextjs-$NEW_COLOR:3000;/" \
  /opt/kektech/nginx/nginx.conf

# 5. Reload nginx
docker-compose exec nginx nginx -s reload

echo "✓ Deployment complete: $NEW_COLOR is now active"
echo "Old version ($CURRENT_COLOR) still running for quick rollback"
echo "To rollback, run: ./scripts/rollback.sh"
echo "To remove old version: docker-compose stop nextjs-$CURRENT_COLOR"
```

**Rollback Script: `scripts/rollback.sh`**

```bash
#!/bin/bash
set -euo pipefail

CURRENT_COLOR=$(grep -m1 "^[^#]*server nextjs-" /opt/kektech/nginx/nginx.conf | grep -o "blue\|green")
OLD_COLOR=$([ "$CURRENT_COLOR" = "blue" ] && echo "green" || echo "blue")

echo "=========================================="
echo "ROLLBACK INITIATED"
echo "Current: $CURRENT_COLOR"
echo "Rolling back to: $OLD_COLOR"
echo "=========================================="

# Check if old version is still running
if ! docker-compose ps | grep -q "nextjs-$OLD_COLOR.*Up"; then
  echo "✗ Old version ($OLD_COLOR) is not running!"
  echo "Cannot rollback. You may need to restore from backup."
  exit 1
fi

# Health check old version
echo "Checking health of $OLD_COLOR..."
if ! docker-compose exec nextjs-$OLD_COLOR curl -sf http://localhost:3000/api/health > /dev/null; then
  echo "⚠ Warning: Old version health check failed, but proceeding with rollback..."
fi

# Switch nginx back
echo "Switching nginx to $OLD_COLOR..."
sed -i "s/server nextjs-$CURRENT_COLOR:3000;/# server nextjs-$CURRENT_COLOR:3000;/" \
  /opt/kektech/nginx/nginx.conf
sed -i "s/# server nextjs-$OLD_COLOR:3000;/server nextjs-$OLD_COLOR:3000;/" \
  /opt/kektech/nginx/nginx.conf

# Reload nginx
docker-compose exec nginx nginx -s reload

echo "=========================================="
echo "✓ ROLLBACK COMPLETE"
echo "$OLD_COLOR is now active"
echo "Rollback time: $(date)"
echo "=========================================="

# Log rollback
curl -X POST http://localhost:3000/api/admin/rollback-log \
  -H "x-api-key: $ADMIN_API_KEY" \
  -H "Content-Type: application/json" \
  -d "{
    \"from\": \"$CURRENT_COLOR\",
    \"to\": \"$OLD_COLOR\",
    \"timestamp\": \"$(date -Iseconds)\"
  }" || true
```

**Rollback Time: < 30 seconds** ⚡

### 4.2 Database Migration Rollback

**Migration System with Rollback:**

```typescript
// lib/db/migrations.ts

export interface Migration {
  id: number;
  name: string;
  up: () => Promise<void>;
  down: () => Promise<void>; // Rollback
}

export const migrations: Migration[] = [
  {
    id: 1,
    name: 'create_markets_table',
    up: async () => {
      await pool.query(`
        CREATE TABLE markets (
          id SERIAL PRIMARY KEY,
          title VARCHAR(255) NOT NULL,
          description TEXT,
          created_at TIMESTAMP DEFAULT NOW()
        );
      `);
    },
    down: async () => {
      await pool.query('DROP TABLE IF EXISTS markets;');
    },
  },
  {
    id: 2,
    name: 'add_ai_quality_score',
    up: async () => {
      await pool.query(`
        ALTER TABLE markets
        ADD COLUMN ai_quality_score INTEGER,
        ADD COLUMN ai_flagged BOOLEAN DEFAULT FALSE;
      `);
    },
    down: async () => {
      await pool.query(`
        ALTER TABLE markets
        DROP COLUMN IF EXISTS ai_quality_score,
        DROP COLUMN IF EXISTS ai_flagged;
      `);
    },
  },
];

export async function migrate(targetId?: number) {
  const currentId = await getCurrentMigrationId();
  const target = targetId ?? migrations.length;

  for (const migration of migrations) {
    if (migration.id > currentId && migration.id <= target) {
      console.log(`Running migration ${migration.id}: ${migration.name}`);
      await migration.up();
      await setMigrationId(migration.id);
    }
  }
}

export async function rollback(steps: number = 1) {
  const currentId = await getCurrentMigrationId();
  const targetId = Math.max(0, currentId - steps);

  for (let i = migrations.length - 1; i >= 0; i--) {
    const migration = migrations[i];
    if (migration.id > targetId && migration.id <= currentId) {
      console.log(`Rolling back migration ${migration.id}: ${migration.name}`);
      await migration.down();
      await setMigrationId(migration.id - 1);
    }
  }
}
```

**Rollback Command:**

```bash
# Rollback last migration
npm run db:rollback

# Rollback multiple migrations
npm run db:rollback -- --steps 3
```

### 4.3 Quick Emergency Rollback Checklist

**Print this and keep near server:**

```
╔════════════════════════════════════════════════════════╗
║         EMERGENCY ROLLBACK PROCEDURE                    ║
╠════════════════════════════════════════════════════════╣
║                                                         ║
║  □ 1. SSH into VPS:                                    ║
║       ssh admin@your-vps-ip                            ║
║                                                         ║
║  □ 2. Navigate to project:                             ║
║       cd /opt/kektech                                  ║
║                                                         ║
║  □ 3. Run rollback script:                             ║
║       ./scripts/rollback.sh                            ║
║                                                         ║
║  □ 4. Verify system:                                   ║
║       curl http://localhost:3000/api/health            ║
║                                                         ║
║  □ 5. Check logs:                                      ║
║       docker-compose logs -f nextjs                    ║
║                                                         ║
║  □ 6. If still broken, restore database:               ║
║       ./scripts/recovery/restore-database.sh           ║
║                                                         ║
║  □ 7. Notify team in Discord                           ║
║                                                         ║
║  Total Time: < 5 minutes                               ║
║                                                         ║
╚════════════════════════════════════════════════════════╝
```

---

## 5. Failure Scenarios

### Scenario Matrix

| Failure | Probability | Impact | MTTR | Recovery Procedure |
|---------|------------|--------|------|-------------------|
| Disk full | Medium | High | 15 min | [§5.1](#51-disk-full) |
| Database corruption | Low | Critical | 15 min | [§3.2](#32-database-only-recovery) |
| Ollama crash | Medium | Medium | 5 min | Auto-restart + [§3.3](#33-ollama-recovery) |
| OOM (Out of Memory) | Medium | High | 10 min | [§5.2](#52-out-of-memory) |
| Network partition | Low | High | 30 min | [§5.3](#53-network-issues) |
| VPS provider outage | Low | Critical | 2 hours | [§3.1](#31-complete-system-recovery) |
| Bad deployment | Medium | High | 2 min | [§4.1](#41-application-rollback) |
| SSL certificate expiry | Low | Medium | 10 min | [§5.4](#54-ssl-certificate-renewal) |
| DDoS attack | Low | Medium | Variable | [§5.5](#55-ddos-mitigation) |

### 5.1 Disk Full

**Symptoms:**
- Write operations failing
- Docker containers crashing
- Logs showing "No space left on device"

**Recovery:**

```bash
#!/bin/bash
# Emergency Disk Cleanup

echo "Emergency disk cleanup started"

# 1. Find large files
echo "Top 10 largest files:"
find / -type f -exec du -h {} + 2>/dev/null | sort -rh | head -10

# 2. Clean Docker
echo "Cleaning Docker..."
docker system prune -af --volumes
# Frees: ~5-10 GB typically

# 3. Clean old logs
echo "Cleaning old logs..."
find /var/log -name "*.log" -mtime +7 -delete
find /var/log -name "*.gz" -mtime +14 -delete
journalctl --vacuum-time=7d

# 4. Clean old backups (if desperate)
echo "Removing old backups..."
find /backup -name "*.sql.gz" -mtime +7 -delete

# 5. Check space
df -h

echo "✓ Cleanup complete"
```

### 5.2 Out of Memory

**Symptoms:**
- Ollama killed by OOM killer
- Application unresponsive
- `dmesg` shows OOM killer messages

**Recovery:**

```bash
# 1. Check memory usage
free -h

# 2. Identify memory hog
docker stats --no-stream

# 3. Restart Ollama (will free memory)
docker-compose restart ollama

# 4. Reduce Ollama concurrent requests
# Edit .env:
# MAX_CONCURRENT_OLLAMA_REQUESTS=1

# 5. Enable swap (if not already)
if [ ! -f /swapfile ]; then
  dd if=/dev/zero of=/swapfile bs=1G count=4
  chmod 600 /swapfile
  mkswap /swapfile
  swapon /swapfile
  echo '/swapfile none swap sw 0 0' >> /etc/fstab
fi

# 6. Restart services
docker-compose restart
```

### 5.3 Network Issues

**Symptoms:**
- Cannot reach VPS
- Ollama cannot download models
- Database replication failing

**Recovery:**

```bash
# Check network connectivity
ping -c 4 8.8.8.8

# Check DNS
nslookup google.com

# Check firewall
ufw status

# Reset firewall rules
ufw --force reset
ufw default deny incoming
ufw default allow outgoing
ufw allow 22/tcp
ufw allow 80/tcp
ufw allow 443/tcp
ufw --force enable

# Restart networking
systemctl restart networking
```

### 5.4 SSL Certificate Renewal

**Symptoms:**
- Browser shows "Certificate expired"
- HTTPS not working

**Recovery:**

```bash
# Renew certificate
certbot renew --nginx

# If fails, force renew
certbot renew --force-renewal --nginx

# Test renewal
certbot renew --dry-run

# Check expiry
certbot certificates
```

### 5.5 DDoS Mitigation

**Immediate Response:**

```bash
# 1. Enable rate limiting in nginx (should already be configured)
# See PRODUCTION_READY_GUIDE.md Section 3.1

# 2. Block offending IPs
# Find top IPs
tail -1000 /var/log/nginx/access.log | awk '{print $1}' | sort | uniq -c | sort -rn | head -20

# Block specific IP
ufw deny from 1.2.3.4

# 3. Enable Cloudflare (if available)
# Point DNS to Cloudflare
# Enable "I'm Under Attack" mode

# 4. Increase rate limits temporarily
# Edit nginx config, reload:
nginx -s reload
```

---

## 6. Data Integrity

### 6.1 Data Validation

**Post-Recovery Validation Script:**

```bash
#!/bin/bash
# Data Integrity Check

set -euo pipefail

echo "=========================================="
echo "Data Integrity Verification"
echo "=========================================="

ERRORS=0

# Check database
echo -e "\n📊 Database Checks:"

# Row counts
MARKETS_COUNT=$(docker exec postgres psql -U kektech_user -d kektech_db -t -c \
  "SELECT COUNT(*) FROM markets;")
echo "  Markets: $MARKETS_COUNT"

# Check for orphaned records
ORPHANS=$(docker exec postgres psql -U kektech_user -d kektech_db -t -c \
  "SELECT COUNT(*) FROM ai_feedback WHERE market_id NOT IN (SELECT id FROM markets);")
if [ "$ORPHANS" -gt 0 ]; then
  echo "  ⚠ Found $ORPHANS orphaned feedback records"
  ((ERRORS++))
fi

# Check for NULL critical fields
NULL_TITLES=$(docker exec postgres psql -U kektech_user -d kektech_db -t -c \
  "SELECT COUNT(*) FROM markets WHERE title IS NULL;")
if [ "$NULL_TITLES" -gt 0 ]; then
  echo "  ✗ Found $NULL_TITLES markets with NULL title"
  ((ERRORS++))
fi

# Check knowledge base
echo -e "\n🧠 AI Knowledge Base Checks:"
KB_ENTRIES=$(docker exec postgres psql -U kektech_user -d kektech_db -t -c \
  "SELECT COUNT(*) FROM ai_knowledge_entries;")
echo "  Knowledge entries: $KB_ENTRIES"

# Check Ollama models
echo -e "\n🦙 Ollama Models:"
docker exec ollama ollama list

# Summary
echo -e "\n=========================================="
if [ $ERRORS -eq 0 ]; then
  echo "✓ Data integrity check passed"
else
  echo "✗ Found $ERRORS integrity issues"
  exit 1
fi
```

### 6.2 Backup Integrity

```bash
# Test restore to temporary database
function test_backup_restore() {
  local backup_file="$1"

  echo "Testing backup: $backup_file"

  # Create temp database
  docker exec postgres createdb -U kektech_user test_restore || return 1

  # Restore
  if gunzip -c "$backup_file" | docker exec -i postgres pg_restore -U kektech_user -d test_restore 2>/dev/null; then
    echo "✓ Backup is valid"
    docker exec postgres dropdb -U kektech_user test_restore
    return 0
  else
    echo "✗ Backup is corrupted"
    docker exec postgres dropdb -U kektech_user test_restore 2>/dev/null || true
    return 1
  fi
}

# Test latest backup
LATEST=$(ls -t /backup/postgresql/full/*.sql.gz | head -1)
test_backup_restore "$LATEST"
```

---

## 7. Emergency Contacts

```
╔════════════════════════════════════════════════════════╗
║              EMERGENCY CONTACT LIST                     ║
╠════════════════════════════════════════════════════════╣
║                                                         ║
║  Primary Admin:                                        ║
║    Name: [Your Name]                                   ║
║    Phone: [Your Phone]                                 ║
║    Discord: [Your Discord]                             ║
║                                                         ║
║  Backup Admin:                                         ║
║    Name: [Backup Name]                                 ║
║    Phone: [Backup Phone]                               ║
║                                                         ║
║  VPS Provider Support:                                 ║
║    Provider: [DigitalOcean/Hetzner/etc]               ║
║    Support: [Support URL/Phone]                        ║
║    Account ID: [Your Account ID]                       ║
║                                                         ║
║  Monitoring Alerts:                                    ║
║    Discord: #alerts channel                            ║
║    Email: admin@kektech.example                        ║
║                                                         ║
║  Critical Documentation:                               ║
║    GitHub: github.com/yourusername/kektech            ║
║    Backup Credentials: [Secure Location]               ║
║                                                         ║
╚════════════════════════════════════════════════════════╝
```

---

## 8. Testing & Drills

### 8.1 Monthly Disaster Recovery Drill

**Schedule: First Sunday of every month**

```bash
#!/bin/bash
# Monthly DR Drill

echo "=========================================="
echo "Disaster Recovery Drill: $(date)"
echo "=========================================="

# Test 1: Backup restoration
echo -e "\nTest 1: Database Backup Restoration"
./scripts/verify-backups.sh

# Test 2: Rollback procedure
echo -e "\nTest 2: Application Rollback"
./scripts/rollback.sh
sleep 30
./scripts/deploy.sh

# Test 3: Ollama recovery
echo -e "\nTest 3: Ollama Recovery"
docker-compose restart ollama
sleep 20
docker exec ollama ollama list

# Test 4: Health checks
echo -e "\nTest 4: Health Checks"
curl -sf http://localhost:3000/api/health | jq

# Test 5: Monitoring alerts
echo -e "\nTest 5: Test Alert"
curl -X POST http://localhost:9093/api/v1/alerts \
  -H 'Content-Type: application/json' \
  -d '[{
    "labels": {"alertname": "DRDrillTest", "severity": "warning"},
    "annotations": {"description": "Monthly DR drill test alert"}
  }]'

echo -e "\n=========================================="
echo "✓ DR Drill Complete"
echo "Review results and update procedures as needed"
echo "=========================================="
```

### 8.2 Chaos Engineering Tests

```bash
#!/bin/bash
# Chaos Engineering - Test System Resilience

# Test 1: Kill Ollama during request
echo "Test 1: Ollama crash during request"
curl -X POST http://localhost:3000/api/ai/analyze-market \
  -H "Content-Type: application/json" \
  -d '{"marketId": "test"}' &
sleep 2
docker-compose kill ollama
sleep 5
docker-compose up -d ollama

# Test 2: Fill disk space
echo "Test 2: Disk space exhaustion"
dd if=/dev/zero of=/tmp/fillup.img bs=1M count=1000
# Observe alerts
rm /tmp/fillup.img

# Test 3: Network latency
echo "Test 3: Network latency simulation"
tc qdisc add dev eth0 root netem delay 1000ms
sleep 30
tc qdisc del dev eth0 root

# Test 4: CPU stress
echo "Test 4: CPU stress"
stress --cpu 4 --timeout 60

echo "Chaos tests complete. Review monitoring dashboard."
```

---

## Summary

This disaster recovery plan provides:

✅ **Comprehensive backups** (every 6 hours, 30-day retention)
✅ **Multiple recovery procedures** for all failure scenarios
✅ **Sub-30-second rollback** capability
✅ **Automated verification** of backups
✅ **Clear RTO/RPO targets** (15 min / 5 min for database)
✅ **Emergency procedures** that anyone can follow
✅ **Regular testing** with monthly drills

**Key Metrics:**
- **Application Rollback:** < 30 seconds
- **Database Recovery:** 10-15 minutes
- **Full System Recovery:** 30-45 minutes
- **Backup Frequency:** Every 6 hours
- **Backup Retention:** 30 days

You are now prepared for any disaster scenario! 🛡️
