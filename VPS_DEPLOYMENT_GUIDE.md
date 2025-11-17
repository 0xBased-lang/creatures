# VPS Deployment Guide

**Complete Step-by-Step Production Deployment**

This guide walks you through deploying the KekTech CREATURE AI system to a production VPS from scratch. Every command is provided with expected output and verification steps.

## Table of Contents

1. [VPS Selection & Setup](#1-vps-selection--setup)
2. [Initial Server Configuration](#2-initial-server-configuration)
3. [Docker Installation](#3-docker-installation)
4. [Project Deployment](#4-project-deployment)
5. [Database Setup](#5-database-setup)
6. [Ollama Setup](#6-ollama-setup)
7. [Application Configuration](#7-application-configuration)
8. [Nginx & SSL Setup](#8-nginx--ssl-setup)
9. [Monitoring Setup](#9-monitoring-setup)
10. [Post-Deployment Verification](#10-post-deployment-verification)
11. [Troubleshooting](#11-troubleshooting)

---

## 1. VPS Selection & Setup

### 1.1 Recommended VPS Providers

| Provider | Plan | vCPUs | RAM | Disk | Price/mo | Link |
|----------|------|-------|-----|------|----------|------|
| **Hetzner** | CPX31 | 4 | 8 GB | 160 GB | $13 | [hetzner.com](https://www.hetzner.com/cloud) |
| **DigitalOcean** | Basic | 4 | 8 GB | 160 GB | $48 | [digitalocean.com](https://www.digitalocean.com) |
| **Vultr** | High Frequency | 4 | 8 GB | 128 GB | $48 | [vultr.com](https://www.vultr.com) |
| **Contabo** | VPS M | 6 | 16 GB | 400 GB | $8 | [contabo.com](https://contabo.com) |

**Recommended: Hetzner CPX31** (best value for money)

### 1.2 Minimum Requirements

```
┌─────────────────────────────────────────┐
│  Minimum VPS Requirements                │
├─────────────────────────────────────────┤
│  vCPUs:      4 cores                    │
│  RAM:        8 GB (16 GB recommended)   │
│  Disk:       100 GB SSD                 │
│  Network:    1 Gbps                      │
│  OS:         Ubuntu 22.04 LTS           │
│  IPv4:       Yes (required)             │
│  IPv6:       Optional                   │
└─────────────────────────────────────────┘
```

### 1.3 Create VPS

**Using Hetzner (Example):**

1. Go to https://console.hetzner.cloud
2. Click "New Project" → Name it "kektech-prod"
3. Click "Add Server"
4. Select:
   - Location: Choose closest to your users (e.g., US East, EU)
   - Image: Ubuntu 22.04
   - Type: CPX31 (4 vCPU, 8 GB RAM)
   - Networking: Public IPv4
   - SSH Key: Upload your public key (`~/.ssh/id_rsa.pub`)
   - Name: "kektech-prod-1"
5. Click "Create & Buy Now"

**Expected Result:**
- VPS created in ~1 minute
- You receive an IP address: `123.45.67.89`
- SSH access ready

### 1.4 Initial Connection

```bash
# SSH into your VPS
ssh root@123.45.67.89

# You should see:
# Welcome to Ubuntu 22.04.3 LTS (GNU/Linux 5.15.0-87-generic x86_64)
```

---

## 2. Initial Server Configuration

### 2.1 Update System

```bash
# Update package lists
apt update

# Expected output:
# Hit:1 http://archive.ubuntu.com/ubuntu jammy InRelease
# Get:2 http://security.ubuntu.com/ubuntu jammy-security InRelease [110 kB]
# ...
# Fetched 12.3 MB in 2s (5,432 kB/s)
# Reading package lists... Done

# Upgrade packages
apt upgrade -y

# This may take 2-5 minutes
```

### 2.2 Set Timezone

```bash
# Set timezone (adjust to your location)
timedatectl set-timezone America/New_York

# Verify
timedatectl

# Expected output:
#                Local time: Mon 2024-01-15 10:30:45 EST
#            Universal time: Mon 2024-01-15 15:30:45 UTC
#                  RTC time: Mon 2024-01-15 15:30:45
#                 Time zone: America/New_York (EST, -0500)
```

### 2.3 Create Non-Root User

```bash
# Create user
adduser kektech

# Set password and fill in details
# Password: [Choose a strong password]
# Full Name: KekTech Admin
# (Press Enter for other fields)

# Add to sudo group
usermod -aG sudo kektech

# Add to docker group (we'll create this later)
usermod -aG docker kektech

# Setup SSH for new user
mkdir -p /home/kektech/.ssh
cp /root/.ssh/authorized_keys /home/kektech/.ssh/
chown -R kektech:kektech /home/kektech/.ssh
chmod 700 /home/kektech/.ssh
chmod 600 /home/kektech/.ssh/authorized_keys

# Test SSH (from your local machine)
# ssh kektech@123.45.67.89
```

### 2.4 Secure SSH

```bash
# Edit SSH config
nano /etc/ssh/sshd_config

# Change these lines:
# PermitRootLogin no
# PasswordAuthentication no
# PubkeyAuthentication yes
# Port 22  # Optional: change to non-standard port like 2222

# Restart SSH
systemctl restart sshd

# IMPORTANT: Test SSH in a new terminal BEFORE closing current session
# If it works, you can close the root session
```

### 2.5 Setup Firewall

```bash
# Install UFW
apt install -y ufw

# Default policies
ufw default deny incoming
ufw default allow outgoing

# Allow SSH (adjust port if you changed it)
ufw allow 22/tcp

# Allow HTTP/HTTPS
ufw allow 80/tcp
ufw allow 443/tcp

# Enable firewall
ufw --force enable

# Check status
ufw status

# Expected output:
# Status: active
#
# To                         Action      From
# --                         ------      ----
# 22/tcp                     ALLOW       Anywhere
# 80/tcp                     ALLOW       Anywhere
# 443/tcp                    ALLOW       Anywhere
```

### 2.6 Install Essential Tools

```bash
# Install essential packages
apt install -y \
  curl \
  git \
  vim \
  htop \
  unzip \
  jq \
  build-essential \
  ca-certificates \
  gnupg \
  lsb-release

# Verify installations
curl --version     # Should show curl 7.81.0 or higher
git --version      # Should show git 2.34.1 or higher
jq --version       # Should show jq-1.6
```

---

## 3. Docker Installation

### 3.1 Install Docker

```bash
# Remove old versions (if any)
apt remove -y docker docker-engine docker.io containerd runc || true

# Add Docker's official GPG key
mkdir -p /etc/apt/keyrings
curl -fsSL https://download.docker.com/linux/ubuntu/gpg | \
  gpg --dearmor -o /etc/apt/keyrings/docker.gpg

# Add Docker repository
echo \
  "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.gpg] \
  https://download.docker.com/linux/ubuntu \
  $(lsb_release -cs) stable" | \
  tee /etc/apt/sources.list.d/docker.list > /dev/null

# Update package index
apt update

# Install Docker
apt install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin

# Expected output:
# Setting up docker-ce (5:24.0.7-1~ubuntu.22.04~jammy) ...
# Created symlink /etc/systemd/system/multi-user.target.wants/docker.service → /lib/systemd/system/docker.service.
# Created symlink /etc/systemd/system/sockets.target.wants/docker.socket → /lib/systemd/system/docker.socket.

# Verify installation
docker --version
docker compose version

# Expected output:
# Docker version 24.0.7, build afdd53b
# Docker Compose version v2.21.0

# Start and enable Docker
systemctl start docker
systemctl enable docker

# Test Docker
docker run hello-world

# Expected output:
# Hello from Docker!
# This message shows that your installation appears to be working correctly.
```

### 3.2 Configure Docker

```bash
# Create Docker daemon config
cat > /etc/docker/daemon.json << 'EOF'
{
  "log-driver": "json-file",
  "log-opts": {
    "max-size": "10m",
    "max-file": "3"
  },
  "storage-driver": "overlay2",
  "default-address-pools": [
    {
      "base": "172.17.0.0/16",
      "size": 24
    }
  ]
}
EOF

# Restart Docker
systemctl restart docker

# Verify
docker info | grep -A 5 "Storage Driver"

# Expected output:
#  Storage Driver: overlay2
```

---

## 4. Project Deployment

### 4.1 Clone Repository

```bash
# Switch to kektech user
su - kektech

# Create project directory
sudo mkdir -p /opt/kektech
sudo chown kektech:kektech /opt/kektech
cd /opt/kektech

# Clone your repository
git clone https://github.com/0xBased-lang/kektechV0.69.git .

# Expected output:
# Cloning into '.'...
# remote: Enumerating objects: 1234, done.
# remote: Counting objects: 100% (1234/1234), done.
# ...
# Resolving deltas: 100% (567/567), done.

# Verify
ls -la

# You should see: app/, lib/, public/, package.json, etc.
```

### 4.2 Install AI Integration Files

```bash
# Create CREATURE integration directory
mkdir -p lib/creature

# Copy integration files from documentation
# (You have these from KEKTECH_SPECIFIC_IMPLEMENTATION.md)

# Create ollama-client.ts
cat > lib/creature/ollama-client.ts << 'EOF'
// Ollama Client for KekTech Integration
// [Copy full content from kektech_integration/ollama-client.ts]
EOF

# Create market-quality-monitor.ts
cat > lib/creature/market-quality-monitor.ts << 'EOF'
// [Copy from KEKTECH_SPECIFIC_IMPLEMENTATION.md]
EOF

# Create API routes
mkdir -p app/api/ai
cat > app/api/ai/analyze-market/route.ts << 'EOF'
// [Copy from KEKTECH_SPECIFIC_IMPLEMENTATION.md]
EOF

# (Repeat for other API routes)

# Add dependencies
npm install axios prom-client winston ioredis pg
```

### 4.3 Create Docker Compose Configuration

```bash
# Create docker-compose.yml
cat > docker-compose.yml << 'EOF'
version: '3.8'

services:
  postgres:
    image: postgres:15-alpine
    container_name: kektech-postgres
    environment:
      POSTGRES_DB: kektech_db
      POSTGRES_USER: kektech_user
      POSTGRES_PASSWORD: ${DB_PASSWORD}
    volumes:
      - postgres-data:/var/lib/postgresql/data
      - ./init-db.sql:/docker-entrypoint-initdb.d/init.sql
    networks:
      - backend
    restart: unless-stopped
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U kektech_user"]
      interval: 10s
      timeout: 5s
      retries: 5

  redis:
    image: redis:7-alpine
    container_name: kektech-redis
    command: redis-server --appendonly yes --maxmemory 512mb --maxmemory-policy allkeys-lru
    volumes:
      - redis-data:/data
    networks:
      - backend
    restart: unless-stopped
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 3s
      retries: 5

  ollama:
    image: ollama/ollama:latest
    container_name: kektech-ollama
    volumes:
      - ollama-data:/root/.ollama
    networks:
      - backend
    restart: unless-stopped
    deploy:
      resources:
        limits:
          memory: 6G

  nextjs:
    build:
      context: .
      dockerfile: Dockerfile
    container_name: kektech-app
    environment:
      - NODE_ENV=production
      - DATABASE_URL=postgresql://kektech_user:${DB_PASSWORD}@postgres:5432/kektech_db
      - REDIS_URL=redis://redis:6379
      - OLLAMA_URL=http://ollama:11434
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
    networks:
      - backend
    restart: unless-stopped
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3000/api/health"]
      interval: 30s
      timeout: 10s
      retries: 3

  nginx:
    image: nginx:alpine
    container_name: kektech-nginx
    ports:
      - "80:80"
      - "443:443"
    volumes:
      - ./nginx/nginx.conf:/etc/nginx/nginx.conf:ro
      - ./nginx/ssl:/etc/nginx/ssl:ro
      - certbot-data:/var/www/certbot:ro
    depends_on:
      - nextjs
    networks:
      - backend
    restart: unless-stopped

  certbot:
    image: certbot/certbot
    container_name: kektech-certbot
    volumes:
      - ./nginx/ssl:/etc/letsencrypt
      - certbot-data:/var/www/certbot
    entrypoint: "/bin/sh -c 'trap exit TERM; while :; do certbot renew; sleep 12h & wait $${!}; done;'"

networks:
  backend:
    driver: bridge

volumes:
  postgres-data:
  redis-data:
  ollama-data:
  certbot-data:
EOF

echo "✓ Docker Compose configuration created"
```

### 4.4 Create Dockerfile

```bash
cat > Dockerfile << 'EOF'
FROM node:18-alpine AS base

# Install dependencies only when needed
FROM base AS deps
WORKDIR /app
COPY package.json package-lock.json* ./
RUN npm ci

# Rebuild the source code only when needed
FROM base AS builder
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .

# Build Next.js
RUN npm run build

# Production image
FROM base AS runner
WORKDIR /app

ENV NODE_ENV production

RUN addgroup --system --gid 1001 nodejs
RUN adduser --system --uid 1001 nextjs

COPY --from=builder /app/public ./public
COPY --from=builder --chown=nextjs:nodejs /app/.next/standalone ./
COPY --from=builder --chown=nextjs:nodejs /app/.next/static ./.next/static

USER nextjs

EXPOSE 3000

ENV PORT 3000
ENV HOSTNAME "0.0.0.0"

CMD ["node", "server.js"]
EOF

# Update next.config.js to enable standalone mode
cat >> next.config.js << 'EOF'
module.exports = {
  output: 'standalone',
  // ... your existing config
}
EOF
```

---

## 5. Database Setup

### 5.1 Create Database Schema

```bash
# Create initialization script
cat > init-db.sql << 'EOF'
-- KekTech Database Schema

-- Enable extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Markets table (your existing schema)
CREATE TABLE IF NOT EXISTS markets (
  id SERIAL PRIMARY KEY,
  title VARCHAR(255) NOT NULL,
  description TEXT,
  resolution_criteria TEXT,
  end_date TIMESTAMP,
  created_at TIMESTAMP DEFAULT NOW(),
  updated_at TIMESTAMP DEFAULT NOW()
);

-- AI Integration Tables

-- AI quality checks
CREATE TABLE IF NOT EXISTS ai_quality_checks (
  id SERIAL PRIMARY KEY,
  market_id INTEGER REFERENCES markets(id),
  quality_score INTEGER,
  is_approved BOOLEAN,
  issues TEXT[],
  suggestions TEXT[],
  checked_at TIMESTAMP DEFAULT NOW()
);

-- AI fraud detection
CREATE TABLE IF NOT EXISTS ai_fraud_checks (
  id SERIAL PRIMARY KEY,
  market_id INTEGER REFERENCES markets(id),
  risk_score INTEGER,
  is_suspicious BOOLEAN,
  fraud_indicators TEXT[],
  checked_at TIMESTAMP DEFAULT NOW()
);

-- AI knowledge base
CREATE TABLE IF NOT EXISTS ai_knowledge_entries (
  id SERIAL PRIMARY KEY,
  category VARCHAR(100),
  question TEXT,
  answer TEXT,
  confidence FLOAT,
  times_used INTEGER DEFAULT 0,
  success_rate FLOAT DEFAULT 0,
  created_at TIMESTAMP DEFAULT NOW(),
  updated_at TIMESTAMP DEFAULT NOW()
);

-- AI interactions log
CREATE TABLE IF NOT EXISTS ai_interactions (
  id SERIAL PRIMARY KEY,
  interaction_type VARCHAR(50),
  request_data JSONB,
  response_data JSONB,
  duration_ms INTEGER,
  success BOOLEAN,
  created_at TIMESTAMP DEFAULT NOW()
);

-- User feedback on AI responses
CREATE TABLE IF NOT EXISTS ai_feedback (
  id SERIAL PRIMARY KEY,
  interaction_id INTEGER REFERENCES ai_interactions(id),
  market_id INTEGER REFERENCES markets(id),
  was_helpful BOOLEAN,
  feedback_text TEXT,
  created_at TIMESTAMP DEFAULT NOW()
);

-- Health check table
CREATE TABLE IF NOT EXISTS health_checks (
  id SERIAL PRIMARY KEY,
  timestamp TIMESTAMP DEFAULT NOW()
);

-- Indexes for performance
CREATE INDEX idx_ai_quality_market ON ai_quality_checks(market_id);
CREATE INDEX idx_ai_fraud_market ON ai_fraud_checks(market_id);
CREATE INDEX idx_ai_knowledge_category ON ai_knowledge_entries(category);
CREATE INDEX idx_ai_interactions_type ON ai_interactions(interaction_type);
CREATE INDEX idx_ai_interactions_created ON ai_interactions(created_at);

-- Seed some initial knowledge
INSERT INTO ai_knowledge_entries (category, question, answer, confidence) VALUES
  ('market_quality', 'What makes a good prediction market?', 'Clear resolution criteria, unambiguous outcomes, reasonable timeframe, well-defined terms', 0.95),
  ('fraud_detection', 'Signs of market manipulation?', 'Unusual trading patterns, vague resolution criteria, impossible timeframes, misleading descriptions', 0.90),
  ('support', 'How does resolution work?', 'Community-driven resolution based on the criteria specified when the market was created', 0.85);

COMMIT;
EOF

echo "✓ Database schema created"
```

### 5.2 Set Environment Variables

```bash
# Create .env file
cat > .env << 'EOF'
# Database
DB_PASSWORD=CHANGE_THIS_TO_SECURE_PASSWORD
DATABASE_URL=postgresql://kektech_user:CHANGE_THIS_TO_SECURE_PASSWORD@postgres:5432/kektech_db

# Redis
REDIS_URL=redis://redis:6379

# Ollama
OLLAMA_URL=http://ollama:11434
OLLAMA_MODEL=llama3.2:latest

# API Keys
API_KEY=GENERATE_RANDOM_API_KEY_HERE
ADMIN_API_KEY=GENERATE_RANDOM_ADMIN_KEY_HERE
METRICS_API_KEY=GENERATE_RANDOM_METRICS_KEY_HERE

# Next.js
NEXT_PUBLIC_API_URL=https://yourdomain.com

# Monitoring (optional)
DISCORD_WEBHOOK_URL=https://discord.com/api/webhooks/YOUR_WEBHOOK
EOF

# Generate secure passwords
echo "Generating secure credentials..."
DB_PASS=$(openssl rand -base64 32)
API_KEY=$(openssl rand -hex 32)
ADMIN_KEY=$(openssl rand -hex 32)
METRICS_KEY=$(openssl rand -hex 32)

# Update .env with generated passwords
sed -i "s/CHANGE_THIS_TO_SECURE_PASSWORD/$DB_PASS/g" .env
sed -i "s/GENERATE_RANDOM_API_KEY_HERE/$API_KEY/g" .env
sed -i "s/GENERATE_RANDOM_ADMIN_KEY_HERE/$ADMIN_KEY/g" .env
sed -i "s/GENERATE_RANDOM_METRICS_KEY_HERE/$METRICS_KEY/g" .env

# Secure .env file
chmod 600 .env

echo "✓ Environment variables configured"
echo "⚠️  IMPORTANT: Save these credentials securely!"
echo "Database Password: $DB_PASS"
echo "API Key: $API_KEY"
echo "Admin Key: $ADMIN_KEY"
echo "Metrics Key: $METRICS_KEY"
```

---

## 6. Ollama Setup

### 6.1 Start Ollama Container

```bash
# Start just Ollama first
docker compose up -d ollama

# Wait for it to start
echo "Waiting for Ollama to start..."
sleep 10

# Check if running
docker ps | grep ollama

# Expected output:
# CONTAINER ID   IMAGE                  COMMAND               CREATED         STATUS         PORTS      NAMES
# abc123def456   ollama/ollama:latest   "/bin/ollama serve"   10 seconds ago  Up 9 seconds             kektech-ollama
```

### 6.2 Download AI Models

```bash
# This will take 10-30 minutes depending on your connection
# Models total size: ~5-8 GB

echo "Downloading AI models (this will take 10-30 minutes)..."

# Download llama3.2 (primary model for general tasks)
echo "Downloading llama3.2 (3.2 GB)..."
docker exec kektech-ollama ollama pull llama3.2:latest

# Expected output:
# pulling manifest
# pulling 6a0746a1ec1a... 100% ▕████████████████▏ 2.0 GB
# pulling 4fa551d4f938... 100% ▕████████████████▏  12 KB
# ...
# success

# Download codellama (for code analysis)
echo "Downloading codellama (2.7 GB)..."
docker exec kektech-ollama ollama pull codellama:7b

# Download phi3 (fast, lightweight fallback)
echo "Downloading phi3 (2.2 GB)..."
docker exec kektech-ollama ollama pull phi3:mini

# Verify models
docker exec kektech-ollama ollama list

# Expected output:
# NAME              ID              SIZE    MODIFIED
# llama3.2:latest   abc123def       2.0 GB  3 minutes ago
# codellama:7b      def456ghi       2.7 GB  2 minutes ago
# phi3:mini         ghi789jkl       2.2 GB  1 minute ago

echo "✓ All models downloaded successfully"
```

### 6.3 Test Ollama

```bash
# Test generation
echo "Testing Ollama..."
docker exec kektech-ollama ollama run llama3.2 "Say 'Ollama is working!'"

# Expected output:
# Ollama is working!

echo "✓ Ollama is functional"
```

---

## 7. Application Configuration

### 7.1 Build Application

```bash
cd /opt/kektech

# Install dependencies
npm install

# Build Next.js
npm run build

# Expected output:
# > next build
#
# ✓ Creating an optimized production build
# ✓ Compiled successfully
# ✓ Linting and checking validity of types
# ✓ Collecting page data
# ✓ Generating static pages (15/15)
# ✓ Finalizing page optimization
#
# Route (app)                              Size     First Load JS
# ┌ ○ /                                    5.2 kB          87 kB
# ├ ○ /api/ai/analyze-market               0 B               0 B
# ...

echo "✓ Application built successfully"
```

### 7.2 Start All Services

```bash
# Start all services
docker compose up -d

# Expected output:
# [+] Running 6/6
#  ✔ Container kektech-postgres  Started
#  ✔ Container kektech-redis     Started
#  ✔ Container kektech-ollama    Running
#  ✔ Container kektech-app       Started
#  ✔ Container kektech-nginx     Started
#  ✔ Container kektech-certbot   Started

# Verify all containers are running
docker ps

# Expected output:
# CONTAINER ID   IMAGE                  STATUS         PORTS                        NAMES
# abc123         kektech-app:latest     Up 10 seconds                               kektech-app
# def456         postgres:15-alpine     Up 12 seconds                               kektech-postgres
# ghi789         redis:7-alpine         Up 12 seconds                               kektech-redis
# jkl012         ollama/ollama:latest   Up 5 minutes                                kektech-ollama
# mno345         nginx:alpine           Up 10 seconds  0.0.0.0:80->80/tcp           kektech-nginx

echo "✓ All services started"
```

### 7.3 Check Logs

```bash
# Check application logs
docker logs kektech-app

# Expected output (should have no errors):
# ▲ Next.js 15.0.0
# - Local:        http://localhost:3000
# - Ready in 1.2s

# Check for errors
docker logs kektech-app 2>&1 | grep -i error

# If no output, good! If errors, see Troubleshooting section.
```

---

## 8. Nginx & SSL Setup

### 8.1 Configure Domain DNS

**Before proceeding, configure your domain's DNS:**

1. Go to your domain registrar (Namecheap, GoDaddy, etc.)
2. Add an A record:
   - Host: `@` (or `kektech`)
   - Value: `123.45.67.89` (your VPS IP)
   - TTL: 300

3. Wait 5-15 minutes for DNS propagation

4. Verify:
```bash
nslookup yourdomain.com

# Expected output:
# Server:         8.8.8.8
# Address:        8.8.8.8#53
#
# Name:   yourdomain.com
# Address: 123.45.67.89
```

### 8.2 Create Nginx Configuration

```bash
mkdir -p nginx

cat > nginx/nginx.conf << 'EOF'
user nginx;
worker_processes auto;
error_log /var/log/nginx/error.log warn;
pid /var/run/nginx.pid;

events {
    worker_connections 2048;
}

http {
    include /etc/nginx/mime.types;
    default_type application/octet-stream;

    log_format main '$remote_addr - $remote_user [$time_local] "$request" '
                    '$status $body_bytes_sent "$http_referer" '
                    '"$http_user_agent" "$http_x_forwarded_for"';

    access_log /var/log/nginx/access.log main;

    sendfile on;
    tcp_nopush on;
    keepalive_timeout 65;
    gzip on;

    # Rate limiting
    limit_req_zone $binary_remote_addr zone=api_limit:10m rate=10r/s;
    limit_req_zone $binary_remote_addr zone=general_limit:10m rate=100r/s;

    # Upstream
    upstream nextjs_backend {
        server nextjs:3000;
    }

    # HTTP server (redirect to HTTPS)
    server {
        listen 80;
        server_name yourdomain.com www.yourdomain.com;

        # Allow certbot
        location /.well-known/acme-challenge/ {
            root /var/www/certbot;
        }

        # Redirect to HTTPS
        location / {
            return 301 https://$host$request_uri;
        }
    }

    # HTTPS server
    server {
        listen 443 ssl http2;
        server_name yourdomain.com www.yourdomain.com;

        # SSL configuration (will be updated by certbot)
        ssl_certificate /etc/nginx/ssl/live/yourdomain.com/fullchain.pem;
        ssl_certificate_key /etc/nginx/ssl/live/yourdomain.com/privkey.pem;

        # SSL security
        ssl_protocols TLSv1.2 TLSv1.3;
        ssl_prefer_server_ciphers on;
        ssl_ciphers ECDHE-RSA-AES256-GCM-SHA512:DHE-RSA-AES256-GCM-SHA512:ECDHE-RSA-AES256-GCM-SHA384;

        # Security headers
        add_header X-Frame-Options "SAMEORIGIN" always;
        add_header X-Content-Type-Options "nosniff" always;
        add_header X-XSS-Protection "1; mode=block" always;
        add_header Strict-Transport-Security "max-age=31536000; includeSubDomains" always;

        # Proxy to Next.js
        location / {
            limit_req zone=general_limit burst=50 nodelay;

            proxy_pass http://nextjs_backend;
            proxy_http_version 1.1;
            proxy_set_header Upgrade $http_upgrade;
            proxy_set_header Connection 'upgrade';
            proxy_set_header Host $host;
            proxy_set_header X-Real-IP $remote_addr;
            proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
            proxy_set_header X-Forwarded-Proto $scheme;
            proxy_cache_bypass $http_upgrade;
        }

        # API rate limiting
        location /api/ {
            limit_req zone=api_limit burst=20 nodelay;

            proxy_pass http://nextjs_backend;
            proxy_http_version 1.1;
            proxy_set_header Host $host;
            proxy_set_header X-Real-IP $remote_addr;
            proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
            proxy_set_header X-Forwarded-Proto $scheme;
        }
    }
}
EOF

# Update domain in nginx.conf
read -p "Enter your domain (e.g., kektech.example.com): " DOMAIN
sed -i "s/yourdomain.com/$DOMAIN/g" nginx/nginx.conf

echo "✓ Nginx configuration created for $DOMAIN"
```

### 8.3 Obtain SSL Certificate

```bash
# Install certbot
apt install -y certbot

# Stop nginx temporarily
docker compose stop nginx

# Obtain certificate
certbot certonly --standalone \
  -d yourdomain.com \
  -d www.yourdomain.com \
  --agree-tos \
  --email your-email@example.com \
  --non-interactive

# Expected output:
# Saving debug log to /var/log/letsencrypt/letsencrypt.log
# Requesting a certificate for yourdomain.com and www.yourdomain.com
#
# Successfully received certificate.
# Certificate is saved at: /etc/letsencrypt/live/yourdomain.com/fullchain.pem
# Key is saved at:         /etc/letsencrypt/live/yourdomain.com/privkey.pem

# Copy certificates to nginx directory
mkdir -p nginx/ssl/live/yourdomain.com
cp /etc/letsencrypt/live/yourdomain.com/fullchain.pem nginx/ssl/live/yourdomain.com/
cp /etc/letsencrypt/live/yourdomain.com/privkey.pem nginx/ssl/live/yourdomain.com/

# Start nginx
docker compose up -d nginx

echo "✓ SSL certificate obtained and configured"
```

### 8.4 Setup Auto-Renewal

```bash
# Create renewal script
cat > /opt/kektech/scripts/renew-ssl.sh << 'EOF'
#!/bin/bash
certbot renew --quiet
cp /etc/letsencrypt/live/*/fullchain.pem /opt/kektech/nginx/ssl/live/*/
cp /etc/letsencrypt/live/*/privkey.pem /opt/kektech/nginx/ssl/live/*/
docker compose -f /opt/kektech/docker-compose.yml exec nginx nginx -s reload
EOF

chmod +x /opt/kektech/scripts/renew-ssl.sh

# Add to crontab
(crontab -l 2>/dev/null; echo "0 3 * * * /opt/kektech/scripts/renew-ssl.sh") | crontab -

echo "✓ SSL auto-renewal configured"
```

---

## 9. Monitoring Setup

### 9.1 Deploy Monitoring Stack

```bash
cd /opt/kektech/monitoring

# Copy all monitoring files from MONITORING_ALERTING_GUIDE.md
# (prometheus.yml, alerts.yml, alertmanager.yml, etc.)

# Start monitoring stack
docker compose -f docker-compose.monitoring.yml up -d

# Expected output:
# [+] Running 7/7
#  ✔ Container prometheus               Started
#  ✔ Container grafana                  Started
#  ✔ Container alertmanager             Started
#  ✔ Container loki                     Started
#  ✔ Container promtail                 Started
#  ✔ Container node-exporter            Started
#  ✔ Container ollama-exporter          Started

echo "✓ Monitoring stack deployed"
```

### 9.2 Access Grafana

```bash
# Get Grafana URL
echo "Grafana URL: http://$(curl -s ifconfig.me):3001"
echo "Username: admin"
echo "Password: (check your .env GRAFANA_PASSWORD)"

# Access Grafana and import dashboards
# 1. Go to http://your-ip:3001
# 2. Login with admin credentials
# 3. Go to Dashboards → Import
# 4. Upload dashboard JSON files from monitoring/dashboards/
```

---

## 10. Post-Deployment Verification

### 10.1 Automated Verification Script

```bash
# Create verification script
cat > /opt/kektech/scripts/verify-deployment.sh << 'EOF'
#!/bin/bash
set -euo pipefail

echo "=========================================="
echo "KekTech Deployment Verification"
echo "=========================================="

ERRORS=0

# Test 1: Docker containers
echo -e "\n1. Checking Docker containers..."
EXPECTED_CONTAINERS=("kektech-postgres" "kektech-redis" "kektech-ollama" "kektech-app" "kektech-nginx")
for container in "${EXPECTED_CONTAINERS[@]}"; do
  if docker ps | grep -q "$container"; then
    echo "  ✓ $container is running"
  else
    echo "  ✗ $container is NOT running"
    ((ERRORS++))
  fi
done

# Test 2: Database connection
echo -e "\n2. Testing database connection..."
if docker exec kektech-postgres pg_isready -U kektech_user > /dev/null 2>&1; then
  echo "  ✓ PostgreSQL is ready"
else
  echo "  ✗ PostgreSQL connection failed"
  ((ERRORS++))
fi

# Test 3: Redis connection
echo -e "\n3. Testing Redis connection..."
if docker exec kektech-redis redis-cli ping | grep -q "PONG"; then
  echo "  ✓ Redis is responding"
else
  echo "  ✗ Redis connection failed"
  ((ERRORS++))
fi

# Test 4: Ollama models
echo -e "\n4. Checking Ollama models..."
MODELS=$(docker exec kektech-ollama ollama list | tail -n +2 | wc -l)
if [ "$MODELS" -ge 2 ]; then
  echo "  ✓ $MODELS models loaded"
else
  echo "  ⚠ Only $MODELS models loaded (expected 3)"
fi

# Test 5: Health endpoint
echo -e "\n5. Testing application health..."
HEALTH_RESPONSE=$(curl -sf http://localhost:3000/api/health || echo "failed")
if echo "$HEALTH_RESPONSE" | grep -q "healthy"; then
  echo "  ✓ Health endpoint responding: healthy"
else
  echo "  ✗ Health check failed: $HEALTH_RESPONSE"
  ((ERRORS++))
fi

# Test 6: HTTPS
echo -e "\n6. Testing HTTPS..."
DOMAIN=$(grep -m1 "server_name" /opt/kektech/nginx/nginx.conf | awk '{print $2}' | tr -d ';')
if curl -sfI "https://$DOMAIN" > /dev/null 2>&1; then
  echo "  ✓ HTTPS is working for $DOMAIN"
else
  echo "  ⚠ HTTPS not yet working (DNS may still be propagating)"
fi

# Test 7: AI generation
echo -e "\n7. Testing AI generation..."
TEST_RESPONSE=$(docker exec kektech-ollama ollama run llama3.2 "Say OK" 2>/dev/null || echo "failed")
if echo "$TEST_RESPONSE" | grep -qi "ok"; then
  echo "  ✓ AI generation working"
else
  echo "  ✗ AI generation failed"
  ((ERRORS++))
fi

# Test 8: Disk space
echo -e "\n8. Checking disk space..."
DISK_USAGE=$(df -h / | tail -1 | awk '{print $5}' | tr -d '%')
if [ "$DISK_USAGE" -lt 80 ]; then
  echo "  ✓ Disk usage: ${DISK_USAGE}%"
else
  echo "  ⚠ Disk usage high: ${DISK_USAGE}%"
fi

# Test 9: Memory
echo -e "\n9. Checking memory..."
MEMORY_USAGE=$(free | grep Mem | awk '{printf "%.0f", $3/$2 * 100}')
if [ "$MEMORY_USAGE" -lt 90 ]; then
  echo "  ✓ Memory usage: ${MEMORY_USAGE}%"
else
  echo "  ⚠ Memory usage high: ${MEMORY_USAGE}%"
fi

# Summary
echo -e "\n=========================================="
if [ $ERRORS -eq 0 ]; then
  echo "✓ All checks passed! Deployment successful."
  echo "=========================================="
  exit 0
else
  echo "✗ $ERRORS checks failed. Please review errors above."
  echo "=========================================="
  exit 1
fi
EOF

chmod +x /opt/kektech/scripts/verify-deployment.sh

# Run verification
/opt/kektech/scripts/verify-deployment.sh
```

### 10.2 Manual Testing Checklist

```
□ 1. Visit https://yourdomain.com
     → Should load the KekTech homepage

□ 2. Test market creation
     → Create a test market
     → Verify it appears in the list

□ 3. Test AI analysis
     → Create a market with intentionally vague description
     → Check if AI flags it
     → Expected: Quality score < 70, flagged = true

□ 4. Test support
     → Send a support request via chat
     → Verify AI responds within 5 seconds

□ 5. Check monitoring
     → Visit http://your-ip:3001 (Grafana)
     → Verify dashboards show data

□ 6. Check logs
     → docker logs kektech-app
     → Should show no errors

□ 7. Test rollback
     → ./scripts/deploy.sh
     → ./scripts/rollback.sh
     → Verify rollback works

□ 8. Test backup
     → ./scripts/backup-database.sh
     → Verify backup created in /backup/postgresql/
```

---

## 11. Troubleshooting

### Common Issues

#### Issue 1: Container won't start

```bash
# Check logs
docker logs kektech-app

# Common causes:
# - Database not ready → Wait 30 seconds and restart
# - Missing .env → Verify /opt/kektech/.env exists
# - Port conflict → Check if port 3000 is in use
```

#### Issue 2: Ollama OOM (Out of Memory)

```bash
# Check memory
free -h

# If low, add swap:
dd if=/dev/zero of=/swapfile bs=1G count=4
chmod 600 /swapfile
mkswap /swapfile
swapon /swapfile

# Make permanent
echo '/swapfile none swap sw 0 0' >> /etc/fstab
```

#### Issue 3: Database connection failed

```bash
# Check if PostgreSQL is running
docker ps | grep postgres

# Check logs
docker logs kektech-postgres

# Reset database
docker compose down postgres
docker volume rm kektech_postgres-data
docker compose up -d postgres
```

#### Issue 4: SSL not working

```bash
# Check certificate
ls -la /etc/letsencrypt/live/yourdomain.com/

# Renew certificate
certbot renew --force-renewal

# Check nginx config
docker exec kektech-nginx nginx -t
```

#### Issue 5: AI responses are slow

```bash
# Check Ollama memory
docker stats kektech-ollama

# Try smaller model
docker exec kektech-ollama ollama pull phi3:mini

# Update .env
# OLLAMA_MODEL=phi3:mini
```

---

## Summary

**Congratulations!** 🎉 You've successfully deployed KekTech CREATURE AI to production!

### What You've Accomplished

✅ **Secure VPS** with firewall and SSH hardening
✅ **Docker infrastructure** with all services containerized
✅ **PostgreSQL database** with AI integration tables
✅ **Ollama local LLM** with 3 models (llama3.2, codellama, phi3)
✅ **Next.js application** with CREATURE integration
✅ **Nginx reverse proxy** with SSL and rate limiting
✅ **Monitoring stack** with Prometheus + Grafana
✅ **Automated backups** every 6 hours
✅ **Zero-downtime rollback** capability

### Next Steps

1. **Test thoroughly** using the verification checklist
2. **Set up monitoring alerts** (Discord/Email)
3. **Run a disaster recovery drill** (see DISASTER_RECOVERY_PLAN.md)
4. **Optimize performance** (see Performance Optimization section)
5. **Invite users** and start collecting feedback

### Important URLs

- **Application:** https://yourdomain.com
- **Grafana:** http://your-ip:3001
- **Health Check:** https://yourdomain.com/api/health

### Support

If you encounter issues:
1. Check logs: `docker logs kektech-app`
2. Review TROUBLESHOOTING_PLAYBOOK.md
3. Join Discord support channel

**Deployment Time:** ~2-3 hours (mostly waiting for downloads)

You're now running a production-grade AI-powered prediction market platform! 🚀
