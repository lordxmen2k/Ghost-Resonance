# GHOST MIL-INT: Command Dashboard Specification
**TICO INTERNET LLC | Secure Intelligence Interface | April 22, 2026**

---

## Executive Overview

The GHOST Command Dashboard is a **secure web interface** providing real-time visibility into the Intelligence Manifold, threat assessments, and cognitive operations. Designed for VCs, DoD evaluators, and cleared analysts to witness GHOST's "awareness" without code access.

**Classification:** UNCLASSIFIED (Demo Environment)  
**Access:** Multi-factor authentication, role-based access control  
**Real-time:** WebSocket streaming of consciousness and resonance events

---

## Dashboard Architecture

### System Diagram

```
┌─────────────────────────────────────────────────────────────────────────┐
│                         CLIENT BROWSER                                   │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌─────────────┐ │
│  │   Dashboard  │  │  Live Feed   │  │   Analyst    │  │   Audit     │ │
│  │   Overview   │  │   (WebSocket)│  │   Workbench  │  │   Trail     │ │
│  └──────────────┘  └──────────────┘  └──────────────┘  └─────────────┘ │
└─────────────────────────────────────────────────────────────────────────┘
                                    │ HTTPS/WSS
                                    ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                      RUST WEB SERVER (Axum/Actix)                        │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌─────────────┐ │
│  │   Auth       │  │   GHOST      │  │   Audit      │  │   Export    │ │
│  │   Layer      │──│   Engine     │──│   Logger     │──│   API       │ │
│  │   (JWT)      │  │   Interface  │  │   (C2)       │  │   (JSON)    │ │
│  └──────────────┘  └──────────────┘  └──────────────┘  └─────────────┘ │
└─────────────────────────────────────────────────────────────────────────┘
                                    │
                    ┌───────────────┼───────────────┐
                    ▼               ▼               ▼
            ┌──────────┐    ┌──────────┐    ┌──────────┐
            │ Manifold │    │ Audit    │    │ Session  │
            │ (JSON)   │    │ Chain    │    │ Store    │
            └──────────┘    └──────────┘    └──────────┘
```

---

## Security Model

### Authentication
- **Primary:** Username + Password (bcrypt, min 12 chars)
- **Secondary:** TOTP (Time-based One-Time Password)
- **Optional:** Hardware security key (FIDO2/WebAuthn)

### Authorization Roles

| Role | Permissions | Typical User |
|------|-------------|--------------|
| **Observer** | View dashboard, read-only | VC evaluators, visitors |
| **Analyst** | Query manifold, view dreams, export reports | Intelligence analysts |
| **Operator** | Trigger manual scans, configure alerts | System operators |
| **Admin** | Full access, user management, audit review | System administrators |

### Session Management
- JWT tokens with 8-hour expiry
- Automatic refresh before expiry
- Session revocation capability
- IP binding (optional)

---

## Dashboard Views

### 1. Command Overview (Landing Page)

**Purpose:** High-level situational awareness at a glance

**Components:**

#### A. Intelligence Manifold Status
```
┌─────────────────────────────────────────────────────────────┐
│ MANIFOLD STATUS                                    [Live]   │
├─────────────────────────────────────────────────────────────┤
│ Total Facts:        1,247,893    ↑ 12,456 (last hour)       │
│ Spatial Coverage:   847 km²      [████████░░] 84%           │
│ Temporal Range:     2021-2026    1,892 days                 │
│ Active Dreams:      47           Dream Cycle: 1,247         │
│ Average Stability:  0.74         [███████░░░] Healthy       │
│ Last Consolidation: 14 minutes ago                          │
└─────────────────────────────────────────────────────────────┘
```

#### B. Current Threat Resonance
```
┌─────────────────────────────────────────────────────────────┐
│ THREAT RESONANCE MATRIX                          [Refresh]  │
├─────────────────────────────────────────────────────────────┤
│                         Critical  High   Medium  Low        │
│ IED/Ambush Pattern      ▓▓▓▓▓▓▓░  ░░░░░░░  ░░░░░  ░░░░░     │
│ Complex Attack          ▓▓▓▓▓░░░  ░░░░░░░  ░░░░░  ░░░░░     │
│ Supply Interdiction     ░░░░░░░░  ▓▓▓▓▓▓░░  ░░░░░  ░░░░░     │
│ Civil Unrest            ░░░░░░░░  ▓▓▓▓░░░░  ▓▓▓░░░  ░░░░░     │
│                                                         │
│ [View Detailed Analysis]  [Export PDF]  [Alert Settings]  │
└─────────────────────────────────────────────────────────────┘
```

#### C. Active Queries
```
┌─────────────────────────────────────────────────────────────┐
│ LIVE QUERIES                                     [Monitor]  │
├─────────────────────────────────────────────────────────────┤
│ ID      Location              Status    Resonance  Time     │
│ ─────────────────────────────────────────────────────────── │
│ Q-2847  Grid 42R PR 12345     ACTIVE    0.91       2m ago   │
│ Q-2846  Sector 7-Alpha        COMPLETE  0.73       5m ago   │
│ Q-2845  Route BLUE            ACTIVE    0.88       8m ago   │
│ Q-2844  Town Y Vicinity       COMPLETE  0.67       12m ago  │
└─────────────────────────────────────────────────────────────┘
```

---

### 2. Live Consciousness Stream

**Purpose:** Real-time visibility into GHOST's "thought process"

**Visual Design:** Terminal-style scrolling feed with color coding

```
┌──────────────────────────────────────────────────────────────────────┐
│ GHOST CONSCIOUSNESS STREAM                               [Live] ■  │
├──────────────────────────────────────────────────────────────────────┤
│ [10:23:47] [CYCLE 154,782] [STATE: PERCEPTION]                       │
│            Focusing on: Sector 7 grid reference                      │
│            Resonant concepts: 23 found                               │
│            Strongest: "Convoy ambush" (0.91)                         │
│                                                                      │
│ [10:23:49] [CYCLE 154,783] [STATE: DREAMING]                         │
│            Synthesizing: Recent logistics + Historical pattern       │
│            Dream: "Potential staging area for indirect fire"          │
│            Confidence: 0.73 | Stability: 0.68                        │
│                                                                      │
│ [10:23:52] [CYCLE 154,784] [STATE: REFLECTION]                       │
│            Examining dream from cycle 152,441                        │
│            Connection: Both involve elevated terrain observation     │
│            Meta-pattern: "High ground advantage in asymmetric ops"   │
│                                                                      │
│ [10:23:55] [CYCLE 154,785] [STATE: DEEP DREAM]                       │
│            Chaining: Staging area → Indirect fire → Counter-battery  │
│            Synthesis: "Recommend counter-battery radar positioning"  │
│            → ALERT TRIGGERED (Resonance > 0.85)                      │
│                                                                      │
│ [10:23:58] [AUDIT] Alert A-4821 logged with C2 chain verification    │
└──────────────────────────────────────────────────────────────────────┘
```

**Features:**
- Pause/Resume stream
- Filter by state (PERCEPTION, DREAMING, etc.)
- Search historical consciousness
- Export to consciousness.json

---

### 3. Threat Analysis Workbench

**Purpose:** Deep-dive analysis of specific threats or regions

#### Query Builder
```
┌─────────────────────────────────────────────────────────────────────┐
│ THREAT QUERY BUILDER                                               │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  Location:  [📍 Grid 42R PR ████████████ ]    [Map Select]         │
│                                                                     │
│  Radius:    [====●====] 50 km           [ 25 ] [ 50 ] [ 100 ]      │
│                                                                     │
│  Timeframe: [2024-01-01] to [2026-04-22]  [Last 30 days ]          │
│                                                                     │
│  Event Types:                                                       │
│  ☑ Battles  ☑ IED/Ambush  ☑ Remote Violence  ☑ Civil Unrest       │
│  ☐ Strategic Dev  ☐ Protests  ☐ Riots                              │
│                                                                     │
│  Minimum Resonance: [████●░░░] 0.70                                │
│                                                                     │
│                    [ RUN QUERY ]  [ SAVE TEMPLATE ]                 │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

#### Resonance Results
```
┌─────────────────────────────────────────────────────────────────────┐
│ QUERY RESULTS: Q-2847                                  [Export]    │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ CURRENT QUERY                                               │   │
│  │ Location: Grid 42R PR 12345 67890                          │   │
│  │ Timestamp: 2026-04-22 10:24:00 UTC                         │   │
│  │                                                             │   │
│  │ OVERALL THREAT ASSESSMENT: HIGH                             │   │
│  │ Primary Pattern: IED/Ambush Resonance                       │   │
│  │ Confidence: 0.91                                            │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                                                                     │
│  RESONANT HISTORICAL EVENTS:                                        │
│  ┌────────────┬────────────┬──────────┬───────────┬────────────┐   │
│  │ Event ID   │ Distance   │ Type     │ Resonance │ Fatalities │   │
│  ├────────────┼────────────┼──────────┼───────────┼────────────┤   │
│  │ AFG-2021-44│ 12.4 km    │ IED      │ 0.91 ▓▓▓▓▓│ 4          │   │
│  │ AFG-2019-22│ 8.2 km     │ Complex  │ 0.87 ▓▓▓▓▓│ 7          │   │
│  │ IRQ-2016-88│ 34.1 km    │ Ambush   │ 0.82 ▓▓▓▓░│ 12         │   │
│  │ AFG-2020-15│ 18.7 km    │ IED      │ 0.79 ▓▓▓▓░│ 2          │   │
│  └────────────┴────────────┴──────────┴───────────┴────────────┘   │
│                                                                     │
│  [View on Map]  [View Details]  [Generate Report]  [Add to Watch]  │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

#### Dream Synthesis Panel
```
┌─────────────────────────────────────────────────────────────────────┐
│ SYNTHETIC THREAT SCENARIOS (Dreams)                                │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  Dream ID: D-15,892                                                 │
│  Generated: 2 minutes ago                                           │
│  Based on: Facts AFG-2021-44721 + IRQ-2016-88912                    │
│                                                                     │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ SCENARIO: "Complex Ambush with Disengagement"               │   │
│  │                                                             │   │
│  │ Probability: 0.73                                           │   │
│  │ Timeline: 48-72 hours                                       │   │
│  │ Location: Route BLUE vicinity, Grid 42R PR 12000 67500     │   │
│  │                                                             │   │
│  │ INDICATORS TO WATCH:                                        │   │
│  │ • Increased radio silence (SIGINT)                          │   │
│  │ • Civilian traffic reduction (OSINT)                        │   │
│  │ • Vehicle maintenance sounds (acoustic)                     │   │
│  │                                                             │   │
│  │ RECOMMENDED COUNTERMEASURES:                                │   │
│  │ • ISR overwatch (drone positioning)                         │   │
│  │ • Route reconnaissance                                      │   │
│  │ • Counter-ambush formations                                 │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                                                                     │
│  [Mark as Validated]  [Share with Team]  [Create Alert Rule]       │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

### 4. Geospatial Intelligence View

**Purpose:** Map-based visualization of resonance patterns

```
┌─────────────────────────────────────────────────────────────────────┐
│ GEOSPATIAL INTELLIGENCE                    [Satellite] [Terrain]   │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│     ┌───────────────────────────────────────────────────────┐      │
│     │                                                       │      │
│     │                    [SATELLITE MAP]                    │      │
│     │                                                       │      │
│     │        🔴 AFG-2021-44                                │      │
│     │           (Res: 0.91)                                │      │
│     │                                                       │      │
│     │     📍 Current Query                                   │      │
│     │        (Resonance: 0.88)                             │      │
│     │                                                       │      │
│     │              🟠 AFG-2019-22                           │      │
│     │                 (Res: 0.87)                           │      │
│     │                                                       │      │
│     │        [Heatmap overlay showing resonance zones]      │      │
│     │                                                       │      │
│     └───────────────────────────────────────────────────────┘      │
│                                                                     │
│  Legend: 🔴 High Resonance (≥0.85)  🟠 Medium (0.70-0.84)          │
│          🟡 Low (0.50-0.69)         ⚪ Historical (all)            │
│                                                                     │
│  Layers: ☑ Resonance Heatmap  ☑ Historical Events  ☐ Dream Zones   │
│          ☑ Route Analysis     ☐ Population Density                 │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

### 5. C2 Audit Trail Viewer

**Purpose:** Tamper-evident decision logging for compliance

```
┌─────────────────────────────────────────────────────────────────────┐
│ C2 AUDIT TRAIL                                          [Verify]   │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  Chain Status: ✅ VERIFIED (Last verification: 2 minutes ago)       │
│  Total Entries: 1,247,893                                           │
│  Hash Algorithm: SHA-256                                            │
│                                                                     │
│  ┌────────────┬────────────────┬──────────┬────────────────────────┐│
│  │ Timestamp  │ Event Type     │ Level    │ Hash (truncated)       ││
│  ├────────────┼────────────────┼──────────┼────────────────────────┤│
│  │ 10:24:17   │ AlertGenerated │ Critical │ a3f7b2...9c8e1d        ││
│  │ 10:24:15   │ DeepDream      │ High     │ 8d2c4e...7f1a9b        ││
│  │ 10:24:12   │ QueryExecuted  │ Medium   │ 2b5e8a...4c6d2f        ││
│  │ 10:24:08   │ ResonanceCalc  │ Low      │ 9f4a1c...3e8b7d        ││
│  └────────────┴────────────────┴──────────┴────────────────────────┘│
│                                                                     │
│  [View Entry Details]  [Export Chain]  [Verify Integrity]          │
│                                                                     │
│  Selected Entry: A-154,782                                          │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ {                                                           │   │
│  │   "timestamp": 1713612000000,                               │   │
│  │   "sequence": 154782,                                       │   │
│  │   "level": "Critical",                                      │   │
│  │   "event": {                                                │   │
│  │     "type": "AlertGenerated",                               │   │
│  │     "alert_id": "A-154782",                                 │   │
│  │     "threat_type": "IED/Ambush",                            │   │
│  │     "location": "42R PR 12345 67890",                       │   │
│  │     "resonance": 0.91,                                      │   │
│  │     "confidence": "High"                                    │   │
│  │   },                                                        │   │
│  │   "prev_hash": "8d2c4e...",                                 │   │
│  │   "entry_hash": "a3f7b2..."                                 │   │
│  │ }                                                           │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

### 6. VC / Executive Summary View

**Purpose:** High-level metrics for investors and leadership

```
┌─────────────────────────────────────────────────────────────────────┐
│ EXECUTIVE DASHBOARD                                    [VC Access] │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  KEY METRICS (Last 30 Days)                                         │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐     │
│  │ Facts Processed │  │ Alerts Generated│  │ Accuracy Rate   │     │
│  │                 │  │                 │  │                 │     │
│  │   1.2M          │  │     247         │  │    89.3%        │     │
│  │   ↑ 23%         │  │   ↑ 15%         │  │   ↑ 4.2%        │     │
│  └─────────────────┘  └─────────────────┘  └─────────────────┘     │
│                                                                     │
│  SYSTEM PERFORMANCE                                                   │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ Query Response Time:  187ms avg  [████████░░] Target: <200ms│   │
│  │ Manifold Growth:      12,456/day [█████████░] On track      │   │
│  │ Dream Quality:        0.74 avg   [███████░░░] Good          │   │
│  │ Uptime:               99.97%     [██████████] Excellent     │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                                                                     │
│  RECENT HIGH-VALUE ALERTS                                           │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ Time     │ Location           │ Type        │ Res  │ Status │   │
│  ├──────────┼────────────────────┼─────────────┼──────┼────────┤   │
│  │ 10:24:17 │ Sector 7           │ IED/Ambush  │ 0.91 │ ACTIVE │   │
│  │ 09:15:42 │ Route BLUE         │ Convoy Risk │ 0.87 │ ACTIVE │   │
│  │ 08:33:21 │ Town Y             │ Civil Unrest│ 0.73 │ CLR    │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                                                                     │
│  [Download Full Report]  [Schedule Demo]  [Contact Engineering]    │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

## API Endpoints

### Authentication
```
POST /api/v1/auth/login
POST /api/v1/auth/logout
POST /api/v1/auth/refresh
GET  /api/v1/auth/me
```

### Dashboard
```
GET  /api/v1/dashboard/overview
GET  /api/v1/dashboard/threat-matrix
GET  /api/v1/dashboard/active-queries
GET  /api/v1/dashboard/metrics
```

### Intelligence
```
POST /api/v1/query              # Submit spatial/temporal query
GET  /api/v1/query/:id/status   # Check query status
GET  /api/v1/query/:id/results  # Get resonance results
POST /api/v1/dream              # Trigger manual dream synthesis
GET  /api/v1/dream/:id          # Get dream details
```

### Stream
```
WS   /api/v1/stream/consciousness  # WebSocket consciousness feed
WS   /api/v1/stream/alerts         # WebSocket alert feed
```

### Audit
```
GET  /api/v1/audit/chain        # Get audit chain
GET  /api/v1/audit/verify       # Verify chain integrity
GET  /api/v1/audit/entry/:id    # Get specific entry
POST /api/v1/audit/export       # Export audit trail
```

---

## Technology Stack

### Backend
- **Framework:** Rust (Axum or Actix-web)
- **Auth:** jsonwebtoken + argon2
- **WebSocket:** tokio-tungstenite
- **Serialization:** serde + serde_json
- **Logging:** tracing + tracing-subscriber

### Frontend
- **Framework:** Vanilla JS or React
- **Styling:** Tailwind CSS or custom CSS
- **Maps:** Leaflet.js (OpenStreetMap)
- **Charts:** Chart.js or D3.js
- **Real-time:** Native WebSocket API

### Deployment
- **Server:** Rust binary + static files
- **Reverse Proxy:** nginx or Caddy
- **TLS:** Let's Encrypt (production)
- **Container:** Docker (optional)

---

## VC Demonstration Flow

### 5-Minute Demo Script

**1. Login (30 seconds)**
- Show secure authentication
- Role-based access control

**2. Overview Dashboard (1 minute)**
- Manifold status (1.2M+ facts)
- Threat resonance matrix
- System health metrics

**3. Live Consciousness (1.5 minutes)**
- Show real-time thought stream
- Point out DREAMING state
- Highlight alert generation

**4. Threat Analysis (1.5 minutes)**
- Run a query on real data
- Show resonance results
- Display dream synthesis

**5. Audit Trail (30 seconds)**
- Show C2 tamper-evident chain
- Verify integrity in real-time
- Export capability

**Closing:** "This isn't just a dashboard—it's proof of a cognitive system that understands the operational environment."

---

## Files

| File | Purpose |
|------|---------|
| `src/dashboard/main.rs` | Rust web server |
| `src/dashboard/auth.rs` | Authentication handlers |
| `src/dashboard/api.rs` | REST API endpoints |
| `src/dashboard/websocket.rs` | WebSocket handlers |
| `static/index.html` | Dashboard HTML |
| `static/css/dashboard.css` | Styling |
| `static/js/dashboard.js` | Frontend logic |
| `static/js/websocket.js` | Real-time updates |

---

**Classification:** UNCLASSIFIED  
**Date:** April 22, 2026  
**Version:** 1.0
