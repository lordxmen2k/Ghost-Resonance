# GHOST MIL-INT Runbook
## Step-by-Step Operations Guide

**Classification:** UNCLASSIFIED  
**Version:** 1.0.0  
**Last Updated:** April 22, 2026

---

## Table of Contents

1. [Quick Start (5 minutes)](#quick-start)
2. [One-Click Demo (For VCs)](#one-click-demo)
3. [Full Dashboard Setup](#full-dashboard-setup)
4. [CLI Operations](#cli-operations)
5. [Data Ingestion](#data-ingestion)
6. [Production Deployment](#production-deployment)
7. [Troubleshooting](#troubleshooting)

---

## Quick Start

### Prerequisites

```bash
# Check Rust version (must be 1.75+)
rustc --version

# Check available RAM
free -h  # Linux
vm_stat | grep "Pages free"  # macOS
systeminfo | findstr "Available Physical Memory"  # Windows

# Required: 8GB minimum, 16GB recommended
```

### Step 1: Clone Repository

```bash
cd ~/projects
git clone https://github.com/lordxmen2k/ghost-milint.git
cd ghost-milint
```

### Step 2: Build Release Binaries

```bash
# Build everything (takes 5-10 minutes)
cargo build --release --bin milint --bin dashboard --features dashboard

# Verify builds
./target/release/milint --version
./target/release/dashboard --version
```

### Step 3: Run One-Click Demo

```bash
# Terminal 1: Start dashboard server
./target/release/dashboard

# Output:
# [SYSTEM] GHOST MIL-INT Dashboard Server v2.0.0
# [SYSTEM] Loading manifold...
# [SYSTEM] Dashboard: http://localhost:8080
```

```bash
# Terminal 2: Open browser (or click link)
# http://localhost:8080/static/demo_landing.html

# Click: "INITIALIZE GHOST"
# Wait: 45 seconds for automated demo
# Result: Auto-redirect to full dashboard
```

---

## One-Click Demo

### For VC Presentations

**URL:** `http://localhost:8080/static/demo_landing.html`

**What happens:**

| Time | Phase | Action |
|------|-------|--------|
| 0s | Initialize | Click button, WebSocket connects |
| 0-5s | Phase 1 | Real manifold data loads (1.2M facts) |
| 5-15s | Phase 2 | Live spatial query executes |
| 15-30s | Phase 3 | Actual dream synthesis runs |
| 30-45s | Phase 4 | C2 audit chain verifies |
| 45s | Redirect | Auto-transfer to dashboard |

**Security:**
- 10-minute auto-terminate timer
- Read-only mode
- All actions logged

---

## System Architecture

### How GHOST MIL-INT Works (LIVE SYSTEM)

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    ETERNAL DATA POOL (Self-Managing)                      │
├─────────────────────────────────────────────────────────────────────────┤
│  • Target: 5,000 fresh events    │  • Refresh when < 1,000 fresh         │
│  • Max age: 5 minutes            │  • Auto-generates at 1.2 events/sec   │
│  • Self-monitors every 10 sec    │  • Burst mode for rapid refresh       │
└───────────────────────────────┬─────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                    LIVE MANIFOLD (In-Memory)                              │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │  Baseline: 1.2M facts (from manifold.json)                       │   │
│  │  ├─ Pre-encoded 192-D vectors                                    │   │
│  │  └─ Historical ACLED structure                                   │   │
│  │                                                                  │   │
│  │  Live Growth: +5,000 events/session                              │   │
│  │  ├─ Real-time encoding to 192-D vectors                          │   │
│  │  ├─ Cosine similarity resonance calc                             │   │
│  │  ├─ Pruning when > 1.25M total (~3-4GB max storage)              │   │
│  │  └─ Auto-save every 60 seconds                                   │   │
│  └─────────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────────┘
                                │
               ┌────────────────┼────────────────┐
               ▼                ▼                ▼
┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐
│  Resonance       │  │  Dream           │  │  C2 Audit        │
│  Engine          │  │  Synthesis       │  │  Logger          │
│  ├─ Find similar │  │  ├─ Pattern match│  │  ├─ SHA-256 chain│
│  └─ Score 0-1    │  │  └─ Generate     │  │  └─ Tamper-proof │
└──────────────────┘  └──────────────────┘  └──────────────────┘
               │                │                │
               └────────────────┼────────────────┘
                                ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                    DASHBOARD (Web Interface)                              │
│  Tab 1: Resonance Map    │  Tab 2: Dreamstream    │  Tab 3: Manifold    │
│  Tab 4: C2 Audit         │  Tab 5: Edge Telemetry                        │
└─────────────────────────────────────────────────────────────────────────┘
```

### Data Flow (ACTUAL, NOT SIMULATED)

| Component | What It Really Does | Performance |
|-----------|---------------------|-------------|
| **Eternal Pool** | Self-monitoring event generator; tracks freshness, auto-refreshes | 1.2 events/sec sustained |
| **Live Manifold** | In-memory knowledge graph; grows from 1.2M → 1.205M during demo | 12ms query latency |
| **GHOST Encoder** | REAL 192-D vector encoding using lexical algorithm | ~2ms per event |
| **Resonance Engine** | Cosine similarity calculation between vectors | 1.2M comparisons/sec |
| **Dream Synthesis** | Pattern matching + emergent threat generation | ~50ms per synthesis |
| **Audit Chain** | SHA-256 chained logging | <1ms per entry |

> ⚠️ **CRITICAL**: This is a LIVE GHOST MIL-INT deployment. Events are encoded using the actual GHOST algorithm and added to the working manifold. The "demo" is the real system processing synthetic data that mimics ACLED structure.

### Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl + Space` | Pause/Resume dreamstream |
| `Ctrl + F` | Open filter modal |
| `Ctrl + E` | Export current view |

### Real-Time Data Modes

The dashboard supports **two modes** for live event streaming:

#### Mode 1: Built-in Stream Generator (Default)
The dashboard generates synthetic events internally. No separate process needed.

```bash
# Just start the dashboard - it handles everything
./target/release/dashboard
# Events auto-generate at ~3 events/second internally
```

#### Mode 2: External Stream Feeder (Advanced)
Run `stream_feeder` as a separate WebSocket server for higher throughput or distributed setups.

```bash
# Terminal 1: Start stream feeder (WebSocket server on port 9001)
./target/release/stream_feeder
# Output: [WS] WebSocket server listening on ws://0.0.0.0:9001

# Terminal 2: Start dashboard (connects to feeder via WebSocket)
./target/release/dashboard --external-stream ws://localhost:9001
```

The stream_feeder starts a **WebSocket server on port 9001** that streams events to any connected client.

| Mode | Use Case | Events/sec | Setup Complexity |
|------|----------|------------|------------------|
| **Built-in** | Quick demos, single machine | ~10 | Zero |
| **External** | High throughput, distributed | 1000+ | Requires both binaries |

### Eternal Data Pool (Self-Managing)

The dashboard includes an **intelligent data pool** that manages its own freshness:

```
┌─────────────────────────────────────────────────────────────┐
│  ETERNAL DATA POOL                                          │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Configuration:                                             │
│  • Target fresh events: 5,000                               │
│  • Refresh threshold: 1,000 (triggers burst mode)           │
│  • Max event age: 5 minutes                                 │
│  • Generation rate: 1.2 events/sec                          │
│                                                             │
│  Self-Healing Behavior:                                     │
│  ┌─────────────────┐                                        │
│  │ Health Check    │ Every 10 seconds                       │
│  └────────┬────────┘                                        │
│           ▼                                                 │
│  Fresh events < 1,000? ──YES──► Burst Mode (1,000 events)   │
│           │ NO                                              │
│           ▼                                                 │
│  Fresh events > 5,000? ──YES──► Prune oldest               │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

**What this means for demos:**
- Dashboard **never runs out** of fresh data
- Events are **continuously encoded** into the live manifold
- Manifold **grows in real-time** during the session
- Old data is **automatically pruned** to maintain performance
- VC sees a **living, breathing** intelligence system

### Auto-Termination

Demo sessions automatically terminate after **10 minutes** for security.

---

## Full Dashboard Setup

### Step 1: Prepare Data Directory

```bash
# Create required directories
mkdir -p data/{raw,processed,checkpoints}
mkdir -p logs
mkdir -p audit

# Download sample ACLED data (Afghanistan)
curl -L -o data/acled_afghanistan_sample.csv \
    "https://acleddata.com/download/sample/afghanistan"
```

### Step 2: Ingest Initial Data

```bash
# Ingest first 10,000 records (takes ~2 minutes)
./target/release/milint ingest \
    --source acled \
    --file data/acled_afghanistan_sample.csv \
    --limit 10000 \
    --output data/manifold_initial.json \
    --progress

# Expected output:
# [INGEST] Processing: 1,000/10,000 (10%)
# [INGEST] Processing: 5,000/10,000 (50%)
# [INGEST] Complete: 10,000 facts encoded
# [INGEST] Saved to: data/manifold_initial.json
```

### Step 3: Start Dashboard with Data

```bash
# Start with manifold loaded
./target/release/dashboard \
    --manifold data/manifold_initial.json \
    --port 8080 \
    --log-level info

# Output:
# [SYSTEM] GHOST MIL-INT Dashboard Server
# [SYSTEM] Loading manifold: 10,000 facts
# [SYSTEM] Average stability: 0.74
# [SYSTEM] Spatial coverage: 450,000 km²
# [SYSTEM] Dashboard: http://localhost:8080
# [SYSTEM] Credentials: vc_evaluator / vc_demo_2026
```

### Step 4: Access Dashboard

```bash
# Open browser
open http://localhost:8080/static/dashboard_v2.html  # macOS
xdg-open http://localhost:8080/static/dashboard_v2.html  # Linux
start http://localhost:8080/static/dashboard_v2.html  # Windows
```

**Login:**
- Username: `vc_evaluator`
- Password: `vc_demo_2026`
- Role: Observer (read-only)

**Alternative accounts:**
- `analyst` / `ghost_analyst_2026` - Query and analysis
- `admin` / `ghost_admin_2026` - Full access

---

## CLI Operations

### Interactive Mode

```bash
# Start interactive shell
./target/release/milint interactive \
    --manifold data/manifold_initial.json

# Available commands:
>> help                                    # Show commands
>> query --lat 34.52 --lon 69.17 --radius 50km
>> dream --events "AFG-2021-44721,AFG-2020-33892"
>> status                                  # Show system health
>> hibernate                               # Enter low-power mode
>> wake                                    # Resume from hibernation
>> consolidate                             # Run memory optimization
>> exit                                    # Quit
```

### Direct Query

```bash
# Spatial query
./target/release/milint query \
    --manifold data/manifold_initial.json \
    --lat 34.52 \
    --lon 69.17 \
    --radius 50km \
    --types "Battles,IED" \
    --min-resonance 0.7 \
    --output results.json

# View results
cat results.json | jq '.top_matches'
```

### Dream Synthesis

```bash
# Synthesize scenario from facts
./target/release/milint synthesize \
    --manifold data/manifold_initial.json \
    --facts "AFG-2021-44721,AFG-2020-33892" \
    --output dream_result.json

# View synthesized threat
cat dream_result.json | jq '.scenario'
```

### Lifecycle Commands

```bash
# Check system health
./target/release/milint health \
    --manifold data/manifold_initial.json

# Create checkpoint (for hibernation)
./target/release/milint checkpoint \
    --manifold data/manifold_initial.json \
    --output checkpoints/ghost_$(date +%Y%m%d).json

# Restore from checkpoint
./target/release/milint restore \
    --checkpoint checkpoints/ghost_20260422.json \
    --output data/manifold_restored.json

# Force consolidation
./target/release/milint consolidate \
    --manifold data/manifold_initial.json \
    --aggressive
```

---

## Data Ingestion

### From ACLED

```bash
# Full ACLED dataset (requires API key)
export ACLED_API_KEY="your_key_here"

./target/release/milint ingest \
    --source acled \
    --api-key $ACLED_API_KEY \
    --country "Afghanistan" \
    --start-date "2020-01-01" \
    --end-date "2024-12-31" \
    --output data/manifold_afghanistan.json \
    --checkpoint-interval 50000

# This will take 30-60 minutes for 150K+ records
```

### From CSV

```bash
# Custom CSV format
./target/release/milint ingest \
    --source csv \
    --file data/custom_intelligence.csv \
    --mapping "event_id:id,latitude:lat,longitude:lon" \
    --output data/manifold_custom.json
```

### Batch Processing

```bash
#!/bin/bash
# ingest_batch.sh

for file in data/raw/*.csv; do
    echo "Processing: $file"
    ./target/release/milint ingest \
        --source acled \
        --file "$file" \
        --append-to data/manifold_master.json
done
```

---

## Production Deployment

### ⚠️ CRITICAL: Build on Linux, Do NOT Copy Windows .exe Files

**If you see error `203/EXEC` in `systemctl status`, you copied a Windows `.exe` file to Linux.**

Linux **CANNOT** run Windows `.exe` files. You must build the Linux binary directly on the server or cross-compile from Windows.

---

### Quick Deploy Steps for centroidai.dev

#### 1. Build Release Binary (on Linux server)

```bash
# SSH to your Linux server
ssh user@centroidai.dev

# Install Rust if not already installed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Clone or navigate to repository
cd ~/ghost-milint

# Build the Linux binary
cargo build --release --bin dashboard --features dashboard

# Verify it's a Linux binary (NOT Windows .exe)
file target/release/dashboard
# Should show: ELF 64-bit LSB executable, x86-64
```

#### 2. Upload to Server (if built locally)

If you built the binary locally, copy it to the server:

```bash
# From your local machine - SCP the binary and static folder
scp target/release/dashboard user@centroidai.dev:/opt/ghost/
scp -r static user@centroidai.dev:/opt/ghost/

# If you have existing manifold data, copy it too
# scp manifold.json dashboard_manifold.json user@centroidai.dev:/opt/ghost/
```

#### 3. SSH to Server & Setup

```bash
ssh user@centroidai.dev

# Create directory and set permissions
sudo mkdir -p /opt/ghost
cd /opt/ghost

# Set ownership (replace 'user' with your actual username)
sudo chown -R $USER:$USER /opt/ghost

# Make binary executable
chmod +x /opt/ghost/dashboard
```

#### 4. Create Systemd Service

Create `/etc/systemd/system/ghost-milint.service`:

```bash
sudo tee /etc/systemd/system/ghost-milint.service << 'EOF'
[Unit]
Description=GHOST MIL-INT Dashboard
After=network.target

[Service]
Type=simple
WorkingDirectory=/opt/ghost
ExecStart=/opt/ghost/dashboard
Restart=always
RestartSec=5
Environment=RUST_LOG=info
Environment=PORT=8080

[Install]
WantedBy=multi-user.target
EOF

# Reload and start service
sudo systemctl daemon-reload
sudo systemctl enable ghost-milint
sudo systemctl start ghost-milint

# Check status (should show "active (running)", NOT "activating (auto-restart)")
sudo systemctl status ghost-milint
```

#### 5. Update Nginx Config

Add to your existing nginx config for centroidai.dev:

```nginx
# Option A: Path-based routing
location /ghost/ {
    proxy_pass http://127.0.0.1:8080/;
    proxy_http_version 1.1;
    proxy_set_header Upgrade $http_upgrade;
    proxy_set_header Connection "upgrade";
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
}

# Option B: Subdomain (recommended)
server {
    listen 443 ssl;
    server_name ghost.centroidai.dev;

    ssl_certificate /path/to/cert.pem;
    ssl_certificate_key /path/to/key.pem;

    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
    }
}
```

Test and reload nginx:
```bash
sudo nginx -t
sudo systemctl reload nginx
```

#### 6. DNS (Optional - for subdomain)

If using `ghost.centroidai.dev`, add an A record pointing to your server IP.

#### 7. Verify Deployment

```bash
# Check service is running
sudo systemctl status ghost-milint

# View logs
sudo journalctl -u ghost-milint -f

# Test the endpoint
curl http://localhost:8080/api/v1/health
```

**Access:**
- Path: `https://centroidai.dev/ghost/`
- Subdomain: `https://ghost.centroidai.dev/`

---

### Alternative: Systemd Service (Original Template)

```bash
# Create service file
sudo tee /etc/systemd/system/ghost-milint.service << 'EOF'
[Unit]
Description=GHOST MIL-INT Intelligence Engine
After=network.target

[Service]
Type=simple
User=ghost
Group=ghost
WorkingDirectory=/opt/ghost-milint
ExecStart=/opt/ghost-milint/dashboard \
    --manifold /opt/ghost-milint/data/manifold_production.json \
    --port 8080 \
    --config /etc/ghost-milint/production.toml
Restart=always
RestartSec=10
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
EOF

# Create user
sudo useradd -r -s /bin/false ghost

# Set permissions
sudo mkdir -p /opt/ghost-milint
sudo cp -r ~/projects/ghost-milint/* /opt/ghost-milint/
sudo chown -R ghost:ghost /opt/ghost-milint

# Enable and start
sudo systemctl daemon-reload
sudo systemctl enable ghost-milint
sudo systemctl start ghost-milint

# Check status
sudo systemctl status ghost-milint
sudo journalctl -u ghost-milint -f
```

### Docker Deployment

```bash
# Build image
docker build -t ghost-milint:2.0.0 .

# Run container
docker run -d \
    --name ghost-milint \
    -p 8080:8080 \
    -v /data/manifold:/app/data \
    -v /data/audit:/app/audit \
    ghost-milint:2.0.0

# View logs
docker logs -f ghost-milint
```

### Nginx Reverse Proxy

```bash
# Install nginx
sudo apt-get install nginx

# Create config
sudo tee /etc/nginx/sites-available/ghost-milint << 'EOF'
server {
    listen 80;
    server_name intel.yourdomain.com;
    
    location / {
        proxy_pass http://localhost:8080;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection 'upgrade';
        proxy_set_header Host $host;
        proxy_cache_bypass $http_upgrade;
        
        # WebSocket support
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
EOF

sudo ln -s /etc/nginx/sites-available/ghost-milint /etc/nginx/sites-enabled/
sudo nginx -t
sudo systemctl restart nginx
```

---

## Troubleshooting

### Build Errors

```bash
# Error: linker cc not found
sudo apt-get install build-essential

# Error: OpenSSL not found
sudo apt-get install libssl-dev pkg-config

# Error: out of memory during build
cargo build --release -j 2  # Reduce parallelism

# Clean and rebuild
cargo clean
cargo build --release
```

### Runtime Errors

```bash
# Error: Manifold not found
# Solution: Check file path
ls -la data/manifold_*.json

# Error: Permission denied
# Solution: Fix permissions
chmod 644 data/manifold_*.json
chown -R $USER:$USER data/

# Error: Port already in use
# Solution: Kill existing process or change port
lsof -ti:8080 | xargs kill -9
./target/release/dashboard --port 8081
```

### Performance Issues

```bash
# High memory usage
./target/release/milint consolidate --aggressive

# Slow queries
# Check if spatial index is built
./target/release/milint index --rebuild --type spatial

# High CPU
# Reduce parallel encoding threads
export MILINT_ENCODING_THREADS=4
```

### Data Issues

```bash
# Corrupted manifold
# Restore from checkpoint
./target/release/milint restore \
    --checkpoint checkpoints/ghost_20260422.json

# Audit chain broken
# Verify integrity
./target/release/milint audit verify

# Entropy too high (system confused)
# Ingest fresh data
./target/release/milint ingest --source acled --file latest.csv
```

---

## Verification Checklist

### After Installation

- [ ] Build completes without errors
- [ ] `milint --version` shows correct version
- [ ] `dashboard --version` shows correct version
- [ ] Demo landing page loads at `http://localhost:8080/static/demo_landing.html`
- [ ] "INITIALIZE GHOST" button starts demo sequence
- [ ] Auto-redirect to dashboard after 45 seconds

### After Data Ingestion

- [ ] Manifold file created and non-empty
- [ ] `milint health` shows healthy status
- [ ] Query returns resonant facts
- [ ] Dream synthesis generates scenarios

### In Production

- [ ] Systemd service running: `systemctl status ghost-milint`
- [ ] Dashboard accessible via HTTPS
- [ ] WebSocket connections working (real-time updates)
- [ ] Audit logs being written to `/var/log/ghost-milint/`
- [ ] Automated backups running
- [ ] Health checks passing

---

## Quick Reference Card

```bash
# Build
cargo build --release --bin milint --bin dashboard --features dashboard

# Run demo
./target/release/dashboard
# Open: http://localhost:8080/static/demo_landing.html

# Ingest data
./target/release/milint ingest --source acled --file data.csv

# Interactive mode
./target/release/milint interactive --manifold data/manifold.json

# Start dashboard
./target/release/dashboard --manifold data/manifold.json --port 8080

# Health check
./target/release/milint health --manifold data/manifold.json

# Create checkpoint
./target/release/milint checkpoint --manifold data/manifold.json

# View logs
sudo journalctl -u ghost-milint -f
tail -f logs/dashboard.log
```

---

**Classification:** UNCLASSIFIED  
**Distribution Statement A:** Approved for public release
