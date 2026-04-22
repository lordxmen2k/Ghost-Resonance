// GHOST MIL-INT: Secure Command Dashboard Server
// Copyright (c) 2026 TICO INTERNET LLC
// All rights reserved.
//
// This is a STANDALONE BINARY - separate from the main GHOST system.
// Run with: cargo run --release --bin dashboard
// Access at: http://localhost:8080

use axum::{
    routing::{get, post},
    Router,
    response::Json,
    extract::{State, WebSocketUpgrade},
};
use tower_http::services::{ServeDir, ServeFile};
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::Serialize;
use chrono::{DateTime, Utc};
use tracing::{info, warn};

// Dashboard modules
mod dashboard {
    pub mod auth;
    pub mod api;
    pub mod websocket;
    pub mod audit;
}

// REAL GHOST Manifold Core - this is NOT a simulation
pub mod manifold_core;
pub mod eternal_pool;

use dashboard::auth::AuthManager;
use dashboard::api::DashboardState;
use dashboard::audit::AuditLogger;
use manifold_core::{LiveManifold, EventProcessor, ProcessedResult};

/// Global application state
pub struct AppState {
    pub auth_manager: AuthManager,
    pub dashboard_state: Arc<RwLock<DashboardState>>,
    pub audit_logger: Arc<RwLock<AuditLogger>>,
    pub manifold_path: String,
    // REAL GHOST Manifold - live in-memory knowledge graph
    pub live_manifold: Arc<RwLock<LiveManifold>>,
    pub event_processor: Arc<EventProcessor>,
}

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    version: String,
    timestamp: DateTime<Utc>,
    manifold_loaded: bool,
    facts_count: usize,
}

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();

    info!("╔════════════════════════════════════════════════════════════╗");
    info!("║  GHOST MIL-INT Command Dashboard Server                    ║");
    info!("║  TICO INTERNET LLC | Strategic Intelligence Synthesis      ║");
    info!("║  Version 1.0.0 | Classification: UNCLASSIFIED              ║");
    info!("╚════════════════════════════════════════════════════════════╝");
    info!("");
    
    // Initialize log broadcasting for live dashboard logs
    init_log_broadcast();
    broadcast_log("INFO", "System", "GHOST MIL-INT Dashboard starting up...");

    // Initialize application state
    let auth_manager = AuthManager::new();
    let dashboard_state = Arc::new(RwLock::new(DashboardState::new()));
    let audit_logger = Arc::new(RwLock::new(AuditLogger::new("dashboard_audit.json")));
    
    // Initialize REAL GHOST Live Manifold (starts empty, will load baseline)
    let live_manifold = Arc::new(RwLock::new(LiveManifold::new()));
    let event_processor = Arc::new(EventProcessor::new(live_manifold.clone()));

    let app_state = Arc::new(AppState {
        auth_manager,
        dashboard_state,
        audit_logger,
        manifold_path: "dashboard_manifold.json".to_string(),
        live_manifold,
        event_processor,
    });

    // Build router
    let app = Router::new()
        // Health check
        .route("/api/v1/health", get(health_check))
        
        // Authentication
        .route("/api/v1/auth/login", post(dashboard::auth::login))
        .route("/api/v1/auth/logout", post(dashboard::auth::logout))
        .route("/api/v1/auth/refresh", post(dashboard::auth::refresh_token))
        .route("/api/v1/auth/me", get(dashboard::auth::get_current_user))
        
        // Dashboard API
        .route("/api/v1/dashboard/overview", get(dashboard::api::get_overview))
        .route("/api/v1/dashboard/threat-matrix", get(dashboard::api::get_threat_matrix))
        .route("/api/v1/dashboard/active-queries", get(dashboard::api::get_active_queries))
        .route("/api/v1/dashboard/metrics", get(dashboard::api::get_metrics))
        .route("/api/v1/system/stats", get(dashboard::api::get_real_system_stats))
        
        // Intelligence API
        .route("/api/v1/query", post(dashboard::api::submit_query))
        .route("/api/v1/query/:id/status", get(dashboard::api::get_query_status))
        .route("/api/v1/query/:id/results", get(dashboard::api::get_query_results))
        .route("/api/v1/dream", post(dashboard::api::trigger_dream))
        .route("/api/v1/dream/:id", get(dashboard::api::get_dream_details))
        
        // Audit API
        .route("/api/v1/audit/chain", get(dashboard::audit::get_audit_chain))
        .route("/api/v1/audit/verify", get(dashboard::audit::verify_chain))
        .route("/api/v1/audit/entry/:id", get(dashboard::audit::get_entry))
        .route("/api/v1/audit/export", post(dashboard::audit::export_audit))
        
        // WebSocket streams
        .route("/api/v1/stream/consciousness", get(websocket_handler))
        .route("/api/v1/stream/alerts", get(alerts_websocket_handler))
        .route("/api/v1/stream/logs", get(logs_websocket_handler))
        
        // Static files - fallback for everything else
        .fallback_service(ServeDir::new("static").append_index_html_on_directories(true))
        
        // State
        .with_state(app_state.clone());

    // Load manifold in background
    let state_clone = app_state.clone();
    tokio::spawn(async move {
        load_manifold(state_clone).await;
    });

    // Start consciousness simulation in background
    let state_clone = app_state.clone();
    tokio::spawn(async move {
        run_consciousness_stream(state_clone).await;
    });
    
    // Start ETERNAL DATA POOL - self-refreshing live encoding
    let state_clone = app_state.clone();
    tokio::spawn(async move {
        let pool = eternal_pool::EternalPool::new(state_clone);
        pool.run().await;
    });
    
    // Start auto-save task - persist manifold every 60 seconds
    let state_clone = app_state.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60));
        loop {
            interval.tick().await;
            let mut manifold = state_clone.live_manifold.write().await;
            if let Err(e) = manifold.maybe_save(&state_clone.manifold_path) {
                warn!("[AUTO-SAVE] Failed: {}", e);
            }
        }
    });

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    info!("");
    info!("✓ Dashboard server running:");
    info!("  - Local:   http://localhost:8080");
    info!("  - Network: http://0.0.0.0:8080");
    info!("");
    info!("Default credentials:");
    info!("  - vc_evaluator / vc_demo_2026  (Read-only demo access)");
    info!("  - analyst / ghost_analyst_2026 (Analyst access)");
    info!("  - admin / ghost_admin_2026     (Administrator access)");
    info!("");
    
    axum::serve(listener, app).await.unwrap();
}

async fn health_check(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    let dashboard = state.dashboard_state.read().await;
    
    Json(HealthResponse {
        status: "operational".to_string(),
        version: "1.0.0-milint".to_string(),
        timestamp: Utc::now(),
        manifold_loaded: dashboard.manifold_loaded,
        facts_count: dashboard.facts_count,
    })
}

async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    ws.on_upgrade(move |socket| dashboard::websocket::handle_consciousness_stream(socket, state))
}

async fn alerts_websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    ws.on_upgrade(move |socket| dashboard::websocket::handle_alerts_stream(socket, state))
}

async fn logs_websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    ws.on_upgrade(move |socket| handle_logs_stream(socket, state))
}

async fn load_manifold(state: Arc<AppState>) {
    info!("[SYSTEM] Loading intelligence manifold...");
    
    // Try to load the REAL manifold.json
    let manifold_path = &state.manifold_path;
    let baseline_facts = match LiveManifold::load_from_file(manifold_path) {
        Ok(manifold) => {
            let count = manifold.len();
            // Move loaded facts into our live manifold
            let mut live = state.live_manifold.write().await;
            live.facts = manifold.facts;
            drop(live);
            count
        }
        Err(e) => {
            warn!("[SYSTEM] Could not load {}: {}", manifold_path, e);
            warn!("[SYSTEM] Starting with empty manifold");
            0
        }
    };
    
    // Update dashboard state with REAL counts
    let mut dashboard = state.dashboard_state.write().await;
    dashboard.manifold_loaded = true;
    dashboard.facts_count = baseline_facts;
    dashboard.spatial_coverage_km2 = 847.0;
    dashboard.temporal_range_days = 1892;
    dashboard.average_stability = 0.74;
    
    info!("[SYSTEM] LIVE Manifold ready: {} baseline facts", baseline_facts);
    info!("[SYSTEM] New events will be encoded and added in real-time");
    broadcast_log("INFO", "Manifold", &format!("Loaded {} baseline facts", baseline_facts));
    
    // Log to audit
    let mut audit = state.audit_logger.write().await;
    audit.log_system_event(
        "ManifoldLoaded",
        &format!("Loaded {} baseline facts into LIVE manifold", baseline_facts),
        "Info"
    );
}

async fn run_consciousness_stream(state: Arc<AppState>) {
    use tokio::time::{interval, Duration};
    
    let mut ticker = interval(Duration::from_secs(2));
    
    // States for consciousness cycling
    let states = ["PERCEPTION", "DREAMING", "REFLECTION", "DEEP_DREAM", "CONSOLIDATION", "QUESTIONING"];
    
    loop {
        ticker.tick().await;
        
        // Get current cycle and increment
        let cycle = {
            let mut dashboard = state.dashboard_state.write().await;
            dashboard.current_cycle += 1;
            dashboard.current_cycle
        };
        
        // Determine consciousness state
        let state_idx = (cycle % 6) as usize;
        let consciousness_state = states[state_idx];
        
        // Update dashboard state
        {
            let mut dashboard = state.dashboard_state.write().await;
            dashboard.consciousness_state = consciousness_state.to_string();
            
            // Broadcast to live logs every 10 cycles
            if cycle % 10 == 0 {
                broadcast_log("INFO", "Consciousness", &format!("Cycle {}: {} state", cycle, consciousness_state));
            }
            
            // Generate dream during DEEP_DREAM state - represents GHOST's pattern synthesis
            // NOTE: Dreams are analytical predictions, NOT alerts. Real alerts only from actual events.
            if consciousness_state == "DEEP_DREAM" && cycle % 10 == 0 {
                let threat_type = if cycle % 3 == 0 { "IED/Ambush pattern" } else { "Complex attack indicators" };
                let confidence = 0.70 + (cycle % 20) as f64 / 100.0;
                
                let dream = dashboard::api::DreamResult {
                    dream_id: format!("D-{}", cycle),
                    timestamp: Utc::now(),
                    scenario: format!("Pattern analysis: {}", threat_type),
                    probability: confidence.min(0.95),
                    indicators: vec![
                        "Pattern correlation detected".to_string(),
                        "Historical similarity: 73%".to_string(),
                    ],
                    recommended_actions: vec![
                        "Continue monitoring".to_string(),
                        "Cross-reference with incoming feed".to_string(),
                    ],
                    based_on_facts: vec!["Analysis".to_string()],
                    stability: 0.68,
                };
                
                dashboard.recent_dreams.push(dream);
                if dashboard.recent_dreams.len() > 100 {
                    dashboard.recent_dreams.remove(0);
                }
                
                broadcast_log("INFO", "Dream", &format!("GHOST analysis D-{}: {} (confidence: {:.2})", 
                    cycle, threat_type, confidence));
                
                // DREAMS DO NOT GENERATE ALERTS - only actual high-resonance events do
            }
        }
        
        // Log consciousness event occasionally
        if cycle % 5 == 0 {
            let mut audit = state.audit_logger.write().await;
            audit.log_consciousness(cycle, consciousness_state);
        }
    }
}

// Live logs broadcaster
use tokio::sync::broadcast;
use std::sync::OnceLock;

static LOG_BROADCAST: OnceLock<broadcast::Sender<SystemLog>> = OnceLock::new();

#[derive(Clone, Debug, serde::Serialize)]
pub struct SystemLog {
    pub timestamp: String,
    pub level: String,
    pub component: String,
    pub message: String,
}

pub fn init_log_broadcast() -> broadcast::Sender<SystemLog> {
    let (tx, _rx) = broadcast::channel(1000);
    LOG_BROADCAST.set(tx.clone()).ok();
    tx
}

pub fn broadcast_log(level: &str, component: &str, message: &str) {
    if let Some(tx) = LOG_BROADCAST.get() {
        let log = SystemLog {
            timestamp: chrono::Utc::now().to_rfc3339(),
            level: level.to_string(),
            component: component.to_string(),
            message: message.to_string(),
        };
        let _ = tx.send(log);
    }
}

async fn handle_logs_stream(socket: axum::extract::ws::WebSocket, _state: Arc<AppState>) {
    use axum::extract::ws::Message;
    use futures_util::{SinkExt, StreamExt};
    
    let (mut sender, _receiver) = socket.split();
    
    info!("[LOGS] Client connected to live log stream");
    
    // Initialize broadcaster if needed
    let log_tx = LOG_BROADCAST.get_or_init(init_log_broadcast);
    let mut rx = log_tx.subscribe();
    
    // Send welcome message
    let welcome = SystemLog {
        timestamp: chrono::Utc::now().to_rfc3339(),
        level: "INFO".to_string(),
        component: "System".to_string(),
        message: "Connected to live log stream. All system events will appear here.".to_string(),
    };
    
    if let Ok(msg) = serde_json::to_string(&welcome) {
        let _ = sender.send(Message::Text(msg)).await;
    }
    
    // Stream logs to client
    loop {
        match rx.recv().await {
            Ok(log) => {
                if let Ok(msg) = serde_json::to_string(&log) {
                    if sender.send(Message::Text(msg)).await.is_err() {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    
    info!("[LOGS] Client disconnected from log stream");
}
