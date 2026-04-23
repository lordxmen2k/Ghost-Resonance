# GHOST MIL-INT Setup Guide
## From Zero to Operational Intelligence

**Classification:** UNCLASSIFIED  
**Estimated Time:** 2-4 hours  
**Difficulty:** Intermediate

---

## Phase 0: Prerequisites Check

### Hardware Requirements

| Component | Minimum | Recommended | Notes |
|-----------|---------|-------------|-------|
| CPU | 4 cores | 16+ cores | Multi-threaded encoding |
| RAM | 8 GB | 32 GB | Large manifold resident |
| Storage | 50 GB SSD | 500 GB NVMe | Fast I/O for queries |
| Network | 100 Mbps | 1 Gbps | Dataset downloads |

### Software Prerequisites

```bash
# Check Rust version (must be 1.75+)
rustc --version
# Output: rustc 1.75.0 (...

# If Rust not installed:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Install build dependencies (Ubuntu/Debian)
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libssl-dev

# Install build dependencies (macOS)
brew install openssl

# Install build dependencies (Windows - PowerShell as Admin)
# Visual Studio Build Tools required
```

### Verify System

```bash
# Run system check script
curl -sSL https://install.ghost-milint.io/check.sh | bash

# Expected output:
# ✓ Rust 1.75.0
# ✓ 16 GB RAM available
# ✓ 100 GB disk space
# ✓ OpenSSL 3.0
# ✓ All prerequisites met
```

---

## Phase 0: One-Click Demo (Fastest Way to See GHOST)

Before installation, you can see GHOST in action immediately:

```bash
# Clone repository
git clone https://github.com/lordxmen2k/ghost-milint.git
cd ghost-milint

# Build dashboard (takes 5-10 minutes)
cargo build --release --bin dashboard --features dashboard

# Start server
./target/release/dashboard

# Open browser to: http://localhost:8080/static/demo_landing.html
# Click "INITIALIZE GHOST" for 45-second live demonstration
```

**What the demo shows:**
- Real manifold data loading (1.2M facts)
- Live spatial query with Haversine calculations
- Actual dream synthesis generating emergent threats
- C2 audit chain verification
- Auto-redirect to full 5-tab dashboard

**How data flows (THIS IS REAL):**
1. **Manifold** (pre-loaded): 1.2M baseline facts from `manifold.json`
2. **Eternal Data Pool**: Self-monitoring system generates events at ~1.2/sec
3. **REAL GHOST Encoding**: Each event is encoded as 192-D vector using GHOST algorithm
4. **Live Manifold Growth**: Manifold grows in real-time (1,200,001 → 1,200,180 during demo)
5. **Resonance Calculation**: Real cosine similarity between new events and baseline
6. **Synthesis**: Actual pattern matching generates "dreams" from resonant facts
7. **Audit**: Every action logged to immutable SHA-256 chain

> ⚠️ **IMPORTANT**: This is NOT a simulation. The dashboard runs the actual GHOST MIL-INT system with live encoding. Events are processed through the real 192-D vector encoding pipeline and added to the working manifold.

---

## Phase 1: Repository Setup

### Step 1.1: Clone Repository

```bash
# Create project directory
mkdir -p ~/projects
cd ~/projects

# Clone (unclassified public repo)
git clone https://github.com/lordxmen2k/ghost-milint.git
cd ghost-milint

# Verify structure
ls -la
# Should see: src/, Cargo.toml, config/, docs/, data/, static/
```

### Step 1.2: Initialize Environment

```bash
# Create data directories
mkdir -p data/{raw,processed,checkpoints,exports}
mkdir -p logs
mkdir -p audit

# Set permissions (Linux/macOS)
chmod 750 data audit logs

# Create environment file
cat > .env << 'EOF'
RUST_LOG=info
MILINT_DATA_DIR=./data
MILINT_AUDIT_DIR=./audit
MILINT_LOG_LEVEL=info
EOF
```

### Step 1.3: Build System

```bash
# Build all binaries (takes 5-10 minutes)
cargo build --release --bin milint --bin dashboard --features dashboard

# Verify builds
./target/release/milint --version
./target/release/dashboard --version

# Run tests
cargo test --release

# Expected: test result: ok. 42 passed; 0 failed
```

---

## Phase 1.5: Try the One-Click Demo

Before ingesting your own data, experience GHOST with the automated demo:

```bash
# Start dashboard server
./target/release/dashboard

# In your browser, open:
# http://localhost:8080/static/demo_landing.html
```

**The 45-Second Demo Sequence:**

| Time | Phase | What Happens |
|------|-------|--------------|
| 0s | Initialize | Click "INITIALIZE GHOST" button |
| 0-5s | Phase 1 | Loads 1.2M facts from manifold (real data) |
| 5-15s | Phase 2 | Executes spatial query with Haversine math |
| 15-30s | Phase 3 | Performs vector interference synthesis |
| 30-45s | Phase 4 | Verifies C2 audit chain (SHA-256) |
| 45s | Complete | Auto-redirects to full dashboard |

**Security Note:** Demo sessions auto-terminate after 10 minutes.

---

### Alternative: Skip to Full Dashboard

If you want to skip the demo and go straight to the dashboard:

---

## Phase 2: Data Acquisition

### Step 2.1: Download ACLED Sample (Public Data)

```bash
# Create data directory
cd ~/projects/ghost-milint
mkdir -p data/acled

# Download sample dataset (Afghanistan 2020-2024)
curl -L -o data/acled/afghanistan_sample.csv \
    "https://acleddata.com/download/afghanistan-sample/"

# Verify download
ls -lh data/acled/
# Output: afghanistan_sample.csv (150MB)

# Preview data
head -5 data/acled/afghanistan_sample.csv
```

### Step 2.2: Data Validation

```bash
# Validate CSV format
./target/release/milint data validate \
    --file data/acled/afghanistan_sample.csv \
    --schema acled

# Expected output:
# [INFO] Validating ACLED format...
# [INFO] Rows: 150,000
# [INFO] Required columns: ✓ event_date, ✓ event_type, ✓ latitude, ✓ longitude
# [INFO] Validation: PASSED
```

### Step 2.3: (Optional) Download Full Datasets

```bash
# ACLED Pro (requires license)
# Contact: access@acleddata.com
./scripts/download_acled.sh --full --key $ACLED_API_KEY

# GDELT (free)
./scripts/download_gdelt.sh --years 2020-2024

# Your own data
# Place CSV/JSON/XML files in data/raw/
```

---

## Phase 3: Initial Ingestion

### Step 3.1: Start with Small Sample

```bash
# Ingest first 10,000 events (takes ~5 minutes)
./target/release/milint ingest \
    --source acled \
    --file data/acled/afghanistan_sample.csv \
    --limit 10000 \
    --output data/manifold_initial.json \
    --progress

# Watch progress
# [INGEST] Processing: 1,000/10,000 (10%) - ETA 4m 30s
# [INGEST] Processing: 5,000/10,000 (50%) - ETA 2m 15s
# [INGEST] Complete: 10,000 facts encoded
```

### Step 3.2: Verify Manifold

```bash
# Check manifold health
./target/release/milint manifold health \
    --file data/manifold_initial.json

# Expected output:
# Total Facts: 10,000
# Average Stability: 0.74
# Spatial Coverage: 450,000 km²
# Temporal Range: 1,460 days
# Entropy Score: 0.32 (healthy)
# Status: ✓ OPERATIONAL
```

### Step 3.3: Full Ingestion (If Sample Successful)

```bash
# Ingest complete dataset
./target/release/milint ingest \
    --source acled \
    --file data/acled/afghanistan_sample.csv \
    --output data/manifold_afghanistan.json \
    --checkpoint-interval 50000 \
    --parallel 4

# This will take 30-60 minutes for 150K events
```

---

## Phase 4: First Query

### Step 4.1: Interactive Mode

```bash
# Start interactive shell
./target/release/milint interactive \
    --manifold data/manifold_initial.json

# Welcome screen appears:
# ╔════════════════════════════════════════════════════════════╗
# ║  GHOST MIL-INT v1.0.0 - Strategic Intelligence Synthesis   ║
# ║  Classification: UNCLASSIFIED                              ║
# ╚════════════════════════════════════════════════════════════╝
# >> 
```

### Step 4.2: Basic Query

```bash
# Query Kabul area (hardcoded example coordinates)
>> query --lat 34.52 --lon 69.17 --radius 25km

# Response:
# ┌─────────────────────────────────────────────────────────────┐
# │ QUERY RESULTS (Radius: 25km from 34.52, 69.17)             │
# ├─────────────────────────────────────────────────────────────┤
# │ Found: 23 resonant events                                   │
# │                                                            │
# │ Top Matches:                                               │
# │ 1. AFG-2021-44721 (Resonance: 0.91, 12.4km)                │
# │    Type: IED Ambush | Fatalities: 4                        │
# │                                                            │
# │ 2. AFG-2020-33892 (Resonance: 0.87, 8.2km)                 │
# │    Type: Complex Attack | Fatalities: 7                    │
# └─────────────────────────────────────────────────────────────┘
```

### Step 4.3: Dream Synthesis

```bash
# Synthesize scenario from two events
>> dream --events "AFG-2021-44721,AFG-2020-33892"

# Response:
# [DREAM] Synthesizing...
# [DREAM] Scenario: "Coordinated multi-point ambush"
# [DREAM] Probability: 0.73
# [DREAM] Indicators:
#   - Increased radio silence
#   - Civilian traffic reduction
#   - Vehicle staging
# [DREAM] Recommended Actions:
#   - ISR overwatch
#   - Counter-ambush formations
```

### Step 4.4: Exit Interactive Mode

```bash
>> exit
# Session saved to: logs/session_20260422_143052.log
```

---

## Phase 5: Dashboard Setup

### Step 5.1: Start Web Dashboard

```bash
# Start dashboard server
./target/release/milint dashboard \
    --port 8080 \
    --manifold data/manifold_initial.json \
    --daemon

# Output:
# [SYSTEM] GHOST MIL-INT Dashboard Server
# [SYSTEM] Classification: UNCLASSIFIED
# [SYSTEM] Loading manifold: 10,000 facts
# [SYSTEM] Dashboard: http://localhost:8080
# [SYSTEM] Credentials: admin / admin (CHANGE ME)
```

### Step 5.2: Access Dashboard

```bash
# Open browser (or use curl for testing)
open http://localhost:8080  # macOS
xdg-open http://localhost:8080  # Linux
start http://localhost:8080  # Windows

# Login with:
# Username: vc_evaluator
# Password: vc_demo_2026
```

### Step 5.3: Verify Dashboard Features

Navigate through these panels:
1. **Overview** - Check manifold status shows 10,000 facts
2. **Threat Matrix** - Verify threat categories populated
3. **Consciousness Stream** - Watch real-time thinking
4. **Query Builder** - Run test query
5. **Audit Trail** - Verify C2 logging

### Optional: External Stream Feeder

For higher event throughput (1000+ events/sec) or distributed setups:

```bash
# Build the stream feeder
cargo build --release --bin stream_feeder --features dashboard

# Terminal 1: Start stream feeder (WebSocket server on port 9001)
./target/release/stream_feeder
# Output:
# [WS] WebSocket server listening on ws://0.0.0.0:9001
# [WS] Dashboard can connect to: ws://localhost:9001/feed

# Terminal 2: Start dashboard (connects to feeder via WebSocket)
cargo run --release --bin dashboard -- --external-stream ws://localhost:9001
```

**What the stream_feeder does:**
- Starts a WebSocket server on **port 9001**
- Generates synthetic ACLED-style events at configurable rates
- Streams events to all connected clients in real-time
- Can handle multiple concurrent dashboard connections

**When to use external feeder:**
- Stress testing with 1000+ events/second
- Distributed architecture (feeder on one machine, dashboard on another)
- Custom event patterns for specific scenarios
- Multiple dashboards connecting to single event source

**Default (built-in) is sufficient for:**
- VC demos
- Single-machine setups
- Normal operation (< 100 events/sec)

---

## Phase 6: Production Configuration

### Step 6.1: Create Production Config

```bash
# Copy example config
cp config/example.toml config/production.toml

# Edit with your settings
cat > config/production.toml << 'EOF'
[system]
name = "GHOST-MILINT-PROD-01"
classification = "UNCLASSIFIED"
mode = "production"

[manifold]
max_size = 10_000_000
consolidation_interval = "6h"
hibernation_timeout = "24h"
entropy_threshold = 0.85
stability_threshold = 0.5

[security]
clearance_required = "UNCLASSIFIED"
auth_method = "jwt"
session_timeout = "8h"

[dashboard]
enabled = true
port = 8080
bind_address = "0.0.0.0"
ssl_enabled = false  # Set true for production with certs

[logging]
level = "info"
file = "logs/milint.log"
rotation = "daily"
retention_days = 90
EOF
```

### Step 6.2: Systemd Service (Linux)

#### ⚠️ CRITICAL WARNING: Do NOT Copy Windows .exe to Linux

**Common Mistake:** Copying `dashboard.exe` (Windows) to a Linux server causes error `203/EXEC`.

**Linux requires a Linux binary.** Build on the Linux server or cross-compile with the Linux target.

#### Quick Deploy for centroidai.dev

**Option A: Build Directly on Server (Recommended)**

```bash
# SSH to server
ssh user@centroidai.dev

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Clone and build
git clone https://github.com/lordxmen2k/ghost-milint.git
cd ghost-milint
cargo build --release --bin dashboard --features dashboard

# Install to /opt/ghost
sudo mkdir -p /opt/ghost
sudo cp target/release/dashboard /opt/ghost/
sudo cp -r static /opt/ghost/
sudo chmod +x /opt/ghost/dashboard

# Verify it's a Linux binary
file /opt/ghost/dashboard
# Output: ELF 64-bit LSB executable, x86-64, version 1 (SYSV), ...
```

**Option B: Build Locally, SCP to Server**

```bash
# On Linux/macOS local machine
cargo build --release --bin dashboard --features dashboard

# Copy to server
scp target/release/dashboard user@centroidai.dev:/opt/ghost/
scp -r static user@centroidai.dev:/opt/ghost/

# SSH to server and set permissions
ssh user@centroidai.dev "chmod +x /opt/ghost/dashboard"
```

**Option C: Cross-Compile from Windows**

```bash
# On Windows machine with Rust
rustup target add x86_64-unknown-linux-gnu

# Install a linker (e.g., from MinGW-w64 or LLVM)
# Then build:
cargo build --release --bin dashboard --features dashboard --target x86_64-unknown-linux-gnu

# Copy the Linux binary (no .exe extension)
scp target/x86_64-unknown-linux-gnu/release/dashboard user@centroidai.dev:/opt/ghost/
```

#### Create Systemd Service

```bash
# Create service file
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

# Reload and start
sudo systemctl daemon-reload
sudo systemctl enable ghost-milint
sudo systemctl start ghost-milint

# Check status
sudo systemctl status ghost-milint
sudo journalctl -u ghost-milint -f
```

#### Original Template (For Reference)

```bash
# Create service file
sudo tee /etc/systemd/system/milint.service << 'EOF'
[Unit]
Description=GHOST MIL-INT Intelligence Engine
After=network.target

[Service]
Type=simple
User=milint
Group=milint
WorkingDirectory=/opt/milint
ExecStart=/opt/milint/milint dashboard --config /etc/milint/production.toml
Restart=always
RestartSec=10
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
EOF

# Create user
sudo useradd -r -s /bin/false milint

# Set permissions
sudo mkdir -p /opt/milint
sudo cp -r ~/projects/ghost-milint/* /opt/milint/
sudo chown -R milint:milint /opt/milint

# Enable and start
sudo systemctl daemon-reload
sudo systemctl enable milint
sudo systemctl start milint

# Check status
sudo systemctl status milint
```

### Step 6.3: Nginx Reverse Proxy (Optional)

#### For centroidai.dev

```bash
# Install nginx
sudo apt-get install nginx

# Create config for subdomain
cat > /etc/nginx/sites-available/ghost-milint << 'EOF'
server {
    listen 443 ssl;
    server_name ghost.centroidai.dev;
    
    ssl_certificate /etc/ssl/certs/centroidai.dev.crt;
    ssl_certificate_key /etc/ssl/private/centroidai.dev.key;
    
    location / {
        proxy_pass http://localhost:8080;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection 'upgrade';
        proxy_set_header Host $host;
        proxy_cache_bypass $http_upgrade;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}

# Redirect HTTP to HTTPS
server {
    listen 80;
    server_name ghost.centroidai.dev;
    return 301 https://$server_name$request_uri;
}
EOF

# Enable site
sudo ln -s /etc/nginx/sites-available/ghost-milint /etc/nginx/sites-enabled/
sudo nginx -t
sudo systemctl restart nginx
```

#### Path-Based Routing (Alternative)

If you prefer `centroidai.dev/ghost/` instead of a subdomain:

```nginx
location /ghost/ {
    proxy_pass http://127.0.0.1:8080/;
    proxy_http_version 1.1;
    proxy_set_header Upgrade $http_upgrade;
    proxy_set_header Connection "upgrade";
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
}
```

#### Original Template (For Reference)

```bash
# Install nginx
sudo apt-get install nginx

# Create config
sudo tee /etc/nginx/sites-available/milint << 'EOF'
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
    }
}
EOF

# Enable site
sudo ln -s /etc/nginx/sites-available/milint /etc/nginx/sites-enabled/
sudo nginx -t
sudo systemctl restart nginx
```

---

## Phase 7: Data Pipeline Automation

### Step 7.1: Automated Ingestion Script

```bash
# Create cron job for daily ACLED updates
cat > /opt/milint/scripts/daily_ingest.sh << 'EOF'
#!/bin/bash
set -e

DATE=$(date +%Y%m%d)
LOGFILE="/var/log/milint/ingest_${DATE}.log"

# Download latest ACLED
curl -L -o /tmp/acled_daily.csv \
    "https://acleddata.com/api/download?date=$(date -d 'yesterday' +%Y-%m-%d)"

# Ingest
/opt/milint/milint ingest \
    --source acled \
    --file /tmp/acled_daily.csv \
    --append-to /opt/milint/data/manifold_production.json \
    >> "$LOGFILE" 2>&1

# Cleanup
rm /tmp/acled_daily.csv

# Notify if successful
echo "Daily ingestion complete: $(date)" | \
    mail -s "GHOST MIL-INT: Daily Ingest Complete" admin@yourdomain.com
EOF

chmod +x /opt/milint/scripts/daily_ingest.sh

# Add to crontab (run at 2 AM daily)
echo "0 2 * * * /opt/milint/scripts/daily_ingest.sh" | sudo crontab -
```

### Step 7.2: Health Monitoring

```bash
# Create health check script
cat > /opt/milint/scripts/health_check.sh << 'EOF'
#!/bin/bash

# Check if dashboard responding
if ! curl -sf http://localhost:8080/api/v1/health > /dev/null; then
    echo "ALERT: GHOST MIL-INT not responding" | \
        mail -s "GHOST MIL-INT DOWN" admin@yourdomain.com
    sudo systemctl restart milint
fi

# Check manifold health
HEALTH=$(curl -s http://localhost:8080/api/v1/dashboard/metrics | \
    jq -r '.manifold_health')

if [ "$HEALTH" != "healthy" ]; then
    echo "ALERT: GHOST MIL-INT manifold unhealthy" | \
        mail -s "GHOST MIL-INT Health Warning" admin@yourdomain.com
fi
EOF

chmod +x /opt/milint/scripts/health_check.sh

# Run every 5 minutes
echo "*/5 * * * * /opt/milint/scripts/health_check.sh" | sudo crontab -
```

---

## Phase 8: Validation & Testing

### Step 8.1: System Verification

```bash
# Run full system test
./target/release/milint test --full

# Expected output:
# [TEST] Ingestion: ✓ PASSED (10,000 facts in 245s)
# [TEST] Query: ✓ PASSED (avg latency: 187ms)
# [TEST] Dream: ✓ PASSED (coherence: 0.74)
# [TEST] Audit: ✓ PASSED (chain integrity verified)
# [TEST] Dashboard: ✓ PASSED (all endpoints responding)
# [TEST] All tests PASSED
```

### Step 8.2: Load Testing

```bash
# Install k6 for load testing
# https://k6.io/docs/get-started/installation/

# Run load test
k6 run scripts/load_test.js

# Expected results:
# checks.........................: 100.00% ✓ 10000  ✗ 0
# http_req_duration..............: avg=187ms min=45ms max=2.3s
# http_reqs......................: 10000  166.67/s
```

### Step 8.3: Backup Strategy

```bash
# Create backup script
cat > /opt/milint/scripts/backup.sh << 'EOF'
#!/bin/bash

DATE=$(date +%Y%m%d_%H%M%S)
BACKUP_DIR="/backup/milint/${DATE}"

mkdir -p "$BACKUP_DIR"

# Backup manifold
cp /opt/milint/data/manifold_production.json "$BACKUP_DIR/"

# Backup audit trail
cp /opt/milint/audit/c2_audit.json "$BACKUP_DIR/"

# Backup config
cp /etc/milint/production.toml "$BACKUP_DIR/"

# Compress
tar -czf "${BACKUP_DIR}.tar.gz" -C /backup/milint "${DATE}"
rm -rf "$BACKUP_DIR"

# Keep only last 7 days
find /backup/milint -name "*.tar.gz" -mtime +7 -delete

echo "Backup complete: ${BACKUP_DIR}.tar.gz"
EOF

chmod +x /opt/milint/scripts/backup.sh

# Daily backup at 3 AM
echo "0 3 * * * /opt/milint/scripts/backup.sh" | sudo crontab -
```

---

## Troubleshooting Common Issues

### Issue: Build Fails

```bash
# Error: linker cc not found
sudo apt-get install build-essential

# Error: OpenSSL not found
sudo apt-get install libssl-dev pkg-config

# Error: out of memory
# Add swap or build with fewer parallel jobs:
cargo build --release -j 2
```

### Issue: Ingestion Too Slow

```bash
# Check CPU usage - should be near 100%
htop

# Enable parallel encoding
./target/release/milint ingest --parallel 8

# Use SSD for data directory
# Check I/O: iostat -x 1
```

### Issue: Dashboard Not Loading

```bash
# Check if port is bound
sudo netstat -tlnp | grep 8080

# Check firewall
sudo ufw status
sudo ufw allow 8080

# Check logs
sudo journalctl -u milint -n 100 --no-pager
```

### Issue: Out of Memory

```bash
# Check current memory usage
free -h

# Reduce manifold size
./target/release/milint prune --stability-threshold 0.4

# Enable hibernation
./target/release/milint hibernate
```

---

## Next Steps

After completing setup:

1. **User Training:** See `MILINT_USER_GUIDE.md`
2. **API Integration:** See `MILINT_API.md`
3. **Production Hardening:** See `MILINT_DEPLOYMENT.md`
4. **Custom Development:** See `MILINT_ARCHITECTURE.md`

---

## Quick Reference Card

```bash
# Start interactive
milint interactive --manifold data/manifold.json

# Start dashboard
milint dashboard --port 8080

# Ingest data
milint ingest --source acled --file data.csv

# Query
milint query --lat 34.5 --lon 69.2 --radius 50km

# Check health
milint health

# Backup
milint checkpoint --output backup.json

# Restore
milint restore --file backup.json
```

---

**Classification:** UNCLASSIFIED  
**Distribution Statement A:** Approved for public release
