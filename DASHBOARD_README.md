# GHOST MIL-INT Command Dashboard

Secure web interface for the GHOST Strategic Intelligence Synthesis Engine.

## Quick Start

```bash
# Build the dashboard
cargo build --release --bin dashboard --features dashboard

# Run the server
./target/release/dashboard

# Access the dashboard
# Open http://localhost:8080 in your browser
```

## Default Login Credentials

| Username | Password | Role | Access Level |
|----------|----------|------|--------------|
| `vc_evaluator` | `vc_demo_2026` | Observer | Read-only demo access |
| `analyst` | `ghost_analyst_2026` | Analyst | Query and analysis |
| `admin` | `ghost_admin_2026` | Administrator | Full system access |

## API Endpoints

### Health
- `GET /api/v1/health` - System status

### Authentication
- `POST /api/v1/auth/login` - Authenticate user
- `POST /api/v1/auth/logout` - End session
- `GET /api/v1/auth/me` - Current user info

### Dashboard
- `GET /api/v1/dashboard/overview` - System overview
- `GET /api/v1/dashboard/threat-matrix` - Threat assessment
- `GET /api/v1/dashboard/metrics` - Performance metrics

### Intelligence
- `POST /api/v1/query` - Submit spatial/temporal query
- `GET /api/v1/query/:id/results` - Get query results
- `POST /api/v1/dream` - Trigger dream synthesis

### Real-time Streams
- `WS /api/v1/stream/consciousness` - Live consciousness feed
- `WS /api/v1/stream/alerts` - Live alert feed

### Audit
- `GET /api/v1/audit/chain` - C2 audit trail
- `GET /api/v1/audit/verify` - Verify chain integrity

## Features

- **Real-time Consciousness Stream:** Watch GHOST think in real-time
- **Threat Resonance Matrix:** Visual threat assessment
- **Query Builder:** Interactive intelligence analysis
- **Dream Synthesis:** Autonomous scenario generation
- **C2 Audit Trail:** Tamper-evident decision logging
- **Executive Dashboard:** VC/investor metrics view

## Security

- JWT-based authentication
- Role-based access control
- Session management
- Audit logging

## Classification

**UNCLASSIFIED** - Demo environment

Production deployment requires:
- IL6 accreditation
- Security clearances
- ITAR compliance
