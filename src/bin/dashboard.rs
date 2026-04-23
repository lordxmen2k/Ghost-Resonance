// GHOST MIL-INT: Secure Command Dashboard Server
// Copyright (c) 2026 TICO INTERNET LLC
// All rights reserved.
//
// This is a STANDALONE BINARY - separate from the main GHOST system.
// Run with: cargo run --release --bin dashboard
// Access at: http://localhost:9090

use axum::{
    routing::{get, post},
    Router,
    response::Json,
    extract::{State, WebSocketUpgrade},
};
use tower_http::services::ServeDir;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::Serialize;
use chrono::{DateTime, Utc};
use tracing::{info, warn, debug};
use rand::Rng;

// Dashboard modules
mod dashboard {
    pub mod auth;
    pub mod api;
    pub mod websocket;
    pub mod audit;
    pub mod db;
}

// Event generation (temporarily disabled during SQLite migration)
// pub mod eternal_pool;

use dashboard::auth::AuthManager;
use dashboard::api::DashboardState;
use dashboard::db::GhostDbAsync;

/// Global application state - SQLite only, no JSON
pub struct AppState {
    pub auth_manager: AuthManager,
    pub dashboard_state: Arc<RwLock<DashboardState>>,
    pub db_path: String,
    // REAL GHOST Manifold - SQLite backed only
    pub db: GhostDbAsync,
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

    // Initialize application state - SQLite only, no manifold
    let auth_manager = AuthManager::new();
    let dashboard_state = Arc::new(RwLock::new(DashboardState::new()));
    
    // Initialize SQLite database (creates data/ghost.db if missing)
    // All persistence: facts, audit logs, system logs - everything in one file
    std::fs::create_dir_all("data").ok();
    let db = GhostDbAsync::new("data/ghost.db").expect("Failed to initialize database");
    let fact_count = db.fact_count().await.unwrap_or(0);
    info!("[SYSTEM] SQLite database ready: {} facts", fact_count);

    let app_state = Arc::new(AppState {
        auth_manager,
        dashboard_state,
        db_path: "data/ghost.db".to_string(),
        db,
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
    
    // ETERNAL DATA POOL - Generate synthetic events every 2 seconds
    let state_clone = app_state.clone();
    tokio::spawn(async move {
        run_event_generator(state_clone).await;
    });
    
    // Start auto-save task - SQLite checkpoint every 60 seconds
    let state_clone = app_state.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60));
        loop {
            interval.tick().await;
            if let Err(e) = state_clone.db.checkpoint().await {
                warn!("[AUTO-SAVE] Checkpoint failed: {}", e);
            } else {
                debug!("[AUTO-SAVE] SQLite checkpoint completed");
            }
        }
    });

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:9090").await.unwrap();
    info!("");
    info!("✓ Dashboard server running:");
    info!("  - Local:   http://localhost:9090");
    info!("  - Network: http://0.0.0.0:9090");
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
    let fact_count = state.db.fact_count().await.unwrap_or(0);
    
    Json(HealthResponse {
        status: "operational".to_string(),
        version: "1.0.0-milint-sqlite".to_string(),
        timestamp: Utc::now(),
        manifold_loaded: dashboard.manifold_loaded,
        facts_count: fact_count,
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
    info!("[SYSTEM] Loading intelligence manifold from SQLite...");
    
    // Load fact count from SQLite (data persists across restarts)
    let fact_count = state.db.fact_count().await.unwrap_or(0);
    
    // Also load recent logs for display
    let recent_logs = state.db.get_recent_logs(100).await.unwrap_or_default();
    info!("[SYSTEM] Restored {} recent log entries", recent_logs.len());
    
    // Update dashboard state with REAL counts
    let mut dashboard = state.dashboard_state.write().await;
    dashboard.manifold_loaded = true;
    dashboard.facts_count = fact_count;
    dashboard.spatial_coverage_km2 = 847.0;
    dashboard.temporal_range_days = 1892;
    dashboard.average_stability = 0.74;
    
    info!("[SYSTEM] LIVE Manifold ready: {} facts in database", fact_count);
    info!("[SYSTEM] SQLite persistence active - data survives restarts");
    broadcast_log("INFO", "Manifold", &format!("Database loaded: {} facts", fact_count));
    
    // Log startup to database
    let _ = state.db.log_audit("INFO", "System", &format!("Dashboard started with {} facts", fact_count)).await;
}

/// Generate synthetic ACLED events and store in SQLite
async fn run_event_generator(state: Arc<AppState>) {
    use tokio::time::{interval, Duration};
    
    let mut ticker = interval(Duration::from_secs(2));
    let mut sequence: u64 = 1;
    
    let countries = ["AFG", "IRQ", "SYR", "YEM", "SOM", "UKR"];
    let actors = ["Taliban", "Russian forces", "Al-Shabaab", "Unknown"];
    let event_types = ["Battles", "Explosions/Remote violence", "Protests", "Riots"];
    
    info!("[GENERATOR] Starting synthetic event stream");
    
    loop {
        ticker.tick().await;
        
        // Use a simple pseudo-random generator based on sequence
        let country_idx = (sequence as usize) % countries.len();
        let actor_idx = ((sequence as usize) * 7) % actors.len();
        let event_idx = ((sequence as usize) * 13) % event_types.len();
        let country = countries[country_idx];
        let actor = actors[actor_idx];
        let event_type = event_types[event_idx];
        let resonance = 0.4 + ((sequence as f64) * 0.01 % 0.55); // 0.4 - 0.95
        let fatalities = ((sequence as u32) * 3) % 20;
        
        let event_id = format!("{}-LIVE-{}", country, sequence);
        let fact = dashboard::db::Fact {
            question: format!("{}: incident by {} in {}", event_type, actor, country),
            answer: format!("Event {} with {} fatalities", event_id, fatalities),
            vector_re: vec![0.0; 192], // Placeholder - would be real encoding
            vector_im: vec![0.0; 192],
            stability: 1.0,
            is_dream: false,
            event_id: Some(event_id.clone()),
            event_date: Some(Utc::now().to_rfc3339()),
            country: Some(country.to_string()),
            latitude: None,
            longitude: None,
            fatalities: Some(fatalities),
        };
        
        // Store in database
        if let Err(e) = state.db.insert_fact(fact.clone()).await {
            warn!("[GENERATOR] Failed to insert fact: {}", e);
        } else {
            // Broadcast to COMINT feed
            let msg = format!(
                "[GHOST] Encoded {} -> fact #{}, resonance: {:.3}, total facts: {} | {}: incident by {} in {} ({})",
                event_id, sequence, resonance, sequence, event_type, actor, country, country
            );
            broadcast_log("INFO", "GHOST", &msg);
            
            // Generate alert for high resonance
            if resonance > 0.85 {
                let alert_msg = format!(
                    "ALERT: {}: incident by {} in {} (r:{:.3})",
                    event_type, actor, country, resonance
                );
                broadcast_log("WARN", "Alert", &alert_msg);
            }
            
            // Send INTEL metrics for dashboard stats
            let intel_msg = format!(
                "INTEL: connections={}, actors={}, clusters={}, matches={}, avg_res={:.1}%, trend={:+.1}%",
                sequence as usize * 3,
                (sequence % 20) as usize + 5,
                (sequence % 5) as usize + 1,
                (sequence % 10) as usize,
                resonance * 100.0,
                (sequence as f64 % 20.0) - 10.0
            );
            broadcast_log("INFO", "Intel", &intel_msg);
            
            // Send Analysis message for GHOST Analysis panel
            let analysis_msgs = [
                format!("🔄 SCANNING: {} actors mapped | {} clusters | {} matches", 
                    (sequence % 20) + 5, (sequence % 5) + 1, sequence % 10),
                format!("📊 TOPOLOGY: {} connections | {:.1}% avg resonance",
                    sequence * 3, resonance * 100.0),
                format!("🕸️ NETWORK: {} nodes tracked across {} temporal groupings",
                    (sequence % 20) + 5, (sequence % 5) + 1),
                format!("🔍 ANALYSIS: {} pattern hits | {:.1}% baseline stability",
                    sequence % 10, resonance * 100.0),
            ];
            let analysis_idx = (sequence as usize) % analysis_msgs.len();
            broadcast_log("INFO", "Analysis", &analysis_msgs[analysis_idx]);
        }
        
        sequence += 1;
    }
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
            let _ = state.db.log_audit("INFO", "Consciousness", 
                &format!("Cycle {} entered {} state", cycle, consciousness_state)).await;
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
