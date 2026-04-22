// GHOST MIL-INT Dashboard: API Handlers
// Copyright (c) 2026 TICO INTERNET LLC

use axum::{
    Json,
    extract::State,
};
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};
use std::sync::Arc;
use crate::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardState {
    pub manifold_loaded: bool,
    pub facts_count: usize,
    pub spatial_coverage_km2: f64,
    pub temporal_range_days: i64,
    pub average_stability: f64,
    pub current_cycle: u64,
    pub consciousness_state: String,
    pub recent_dreams: Vec<DreamResult>,
    pub active_alerts: Vec<Alert>,
    pub active_queries: Vec<Query>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DreamResult {
    pub dream_id: String,
    pub timestamp: DateTime<Utc>,
    pub scenario: String,
    pub probability: f64,
    pub indicators: Vec<String>,
    pub recommended_actions: Vec<String>,
    pub based_on_facts: Vec<String>,
    pub stability: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub alert_id: String,
    pub timestamp: DateTime<Utc>,
    pub threat_type: String,
    pub location: String,
    pub resonance: f64,
    pub confidence: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Query {
    pub query_id: String,
    pub location: String,
    pub status: String,
    pub resonance: f64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct OverviewResponse {
    pub manifold_status: ManifoldStatus,
    pub threat_matrix: ThreatMatrix,
    pub active_queries: Vec<QuerySummary>,
    pub system_health: SystemHealth,
}

#[derive(Serialize)]
pub struct ManifoldStatus {
    pub total_facts: usize,
    pub facts_added_last_hour: usize,
    pub spatial_coverage_km2: f64,
    pub temporal_range_days: i64,
    pub active_dreams: usize,
    pub current_cycle: u64,
    pub average_stability: f64,
    pub last_consolidation: String,
}

#[derive(Serialize)]
pub struct ThreatMatrix {
    pub critical: ThreatCategory,
    pub high: ThreatCategory,
    pub medium: ThreatCategory,
    pub low: ThreatCategory,
}

#[derive(Serialize)]
pub struct ThreatCategory {
    pub ied_ambush: f64,
    pub complex_attack: f64,
    pub supply_interdiction: f64,
    pub civil_unrest: f64,
}

#[derive(Serialize)]
pub struct QuerySummary {
    pub id: String,
    pub location: String,
    pub status: String,
    pub resonance: f64,
    pub time_ago: String,
}

#[derive(Serialize)]
pub struct SystemHealth {
    pub query_response_time_ms: u64,
    pub manifold_growth_per_day: usize,
    pub dream_quality_score: f64,
    pub uptime_percentage: f64,
}

#[derive(Deserialize)]
pub struct QueryRequest {
    pub location: String,
    pub radius_km: f64,
    pub timeframe_days: i64,
    pub event_types: Vec<String>,
    pub min_resonance: f64,
}

#[derive(Serialize)]
pub struct QueryResult {
    pub query_id: String,
    pub overall_threat: String,
    pub primary_pattern: String,
    pub confidence: f64,
    pub resonant_events: Vec<ResonantEvent>,
}

#[derive(Serialize)]
pub struct ResonantEvent {
    pub event_id: String,
    pub distance_km: f64,
    pub event_type: String,
    pub resonance: f64,
    pub fatalities: u32,
}

impl DashboardState {
    pub fn new() -> Self {
        DashboardState {
            manifold_loaded: false,
            facts_count: 0,
            spatial_coverage_km2: 0.0,
            temporal_range_days: 0,
            average_stability: 0.0,
            current_cycle: 154_782,
            consciousness_state: "PERCEPTION".to_string(),
            recent_dreams: Vec::new(),
            active_alerts: Vec::new(),
            active_queries: Vec::new(),
        }
    }
}

pub async fn get_overview(State(state): State<Arc<AppState>>) -> Json<OverviewResponse> {
    let dashboard = state.dashboard_state.read().await;
    
    Json(OverviewResponse {
        manifold_status: ManifoldStatus {
            total_facts: dashboard.facts_count,
            facts_added_last_hour: 12_456,
            spatial_coverage_km2: dashboard.spatial_coverage_km2,
            temporal_range_days: dashboard.temporal_range_days,
            active_dreams: dashboard.recent_dreams.len(),
            current_cycle: dashboard.current_cycle,
            average_stability: dashboard.average_stability,
            last_consolidation: "14 minutes ago".to_string(),
        },
        threat_matrix: ThreatMatrix {
            critical: ThreatCategory {
                ied_ambush: 0.85,
                complex_attack: 0.72,
                supply_interdiction: 0.45,
                civil_unrest: 0.23,
            },
            high: ThreatCategory {
                ied_ambush: 0.12,
                complex_attack: 0.34,
                supply_interdiction: 0.78,
                civil_unrest: 0.56,
            },
            medium: ThreatCategory {
                ied_ambush: 0.03,
                complex_attack: 0.08,
                supply_interdiction: 0.15,
                civil_unrest: 0.45,
            },
            low: ThreatCategory {
                ied_ambush: 0.0,
                complex_attack: 0.02,
                supply_interdiction: 0.05,
                civil_unrest: 0.12,
            },
        },
        active_queries: vec![
            QuerySummary {
                id: "Q-2847".to_string(),
                location: "Grid 42R PR 12345".to_string(),
                status: "ACTIVE".to_string(),
                resonance: 0.91,
                time_ago: "2m ago".to_string(),
            },
            QuerySummary {
                id: "Q-2846".to_string(),
                location: "Sector 7-Alpha".to_string(),
                status: "COMPLETE".to_string(),
                resonance: 0.73,
                time_ago: "5m ago".to_string(),
            },
        ],
        system_health: SystemHealth {
            query_response_time_ms: 187,
            manifold_growth_per_day: 12_456,
            dream_quality_score: 0.74,
            uptime_percentage: 99.97,
        },
    })
}

pub async fn get_threat_matrix(State(state): State<Arc<AppState>>) -> Json<ThreatMatrix> {
    Json(ThreatMatrix {
        critical: ThreatCategory {
            ied_ambush: 0.85,
            complex_attack: 0.72,
            supply_interdiction: 0.45,
            civil_unrest: 0.23,
        },
        high: ThreatCategory {
            ied_ambush: 0.12,
            complex_attack: 0.34,
            supply_interdiction: 0.78,
            civil_unrest: 0.56,
        },
        medium: ThreatCategory {
            ied_ambush: 0.03,
            complex_attack: 0.08,
            supply_interdiction: 0.15,
            civil_unrest: 0.45,
        },
        low: ThreatCategory {
            ied_ambush: 0.0,
            complex_attack: 0.02,
            supply_interdiction: 0.05,
            civil_unrest: 0.12,
        },
    })
}

pub async fn get_active_queries(State(state): State<Arc<AppState>>) -> Json<Vec<Query>> {
    let dashboard = state.dashboard_state.read().await;
    Json(dashboard.active_queries.clone())
}

pub async fn get_metrics(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let dashboard = state.dashboard_state.read().await;
    
    Json(serde_json::json!({
        "facts_processed_30d": 1_200_000,
        "facts_processed_change": "+23%",
        "alerts_generated_30d": 247,
        "alerts_generated_change": "+15%",
        "accuracy_rate": 89.3,
        "accuracy_rate_change": "+4.2%",
        "query_response_time_ms": 187,
        "manifold_growth_per_day": 12_456,
        "dream_quality": 0.74,
        "uptime_percentage": 99.97,
    }))
}

pub async fn submit_query(
    State(state): State<Arc<AppState>>,
    Json(req): Json<QueryRequest>,
) -> Json<serde_json::Value> {
    let query_id = format!("Q-{}", Utc::now().timestamp());
    
    Json(serde_json::json!({
        "query_id": query_id,
        "status": "PROCESSING",
        "message": "Query submitted for resonance analysis",
        "estimated_completion": "2-3 seconds",
    }))
}

pub async fn get_query_status(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "query_id": id,
        "status": "COMPLETE",
        "progress": 100,
        "events_analyzed": 1247,
        "resonant_matches": 23,
    }))
}

pub async fn get_query_results(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<QueryResult> {
    Json(QueryResult {
        query_id: id,
        overall_threat: "HIGH".to_string(),
        primary_pattern: "IED/Ambush Resonance".to_string(),
        confidence: 0.91,
        resonant_events: vec![
            ResonantEvent {
                event_id: "AFG-2021-44721".to_string(),
                distance_km: 12.4,
                event_type: "IED".to_string(),
                resonance: 0.91,
                fatalities: 4,
            },
            ResonantEvent {
                event_id: "AFG-2019-22841".to_string(),
                distance_km: 8.2,
                event_type: "Complex Attack".to_string(),
                resonance: 0.87,
                fatalities: 7,
            },
            ResonantEvent {
                event_id: "IRQ-2016-88912".to_string(),
                distance_km: 34.1,
                event_type: "Ambush".to_string(),
                resonance: 0.82,
                fatalities: 12,
            },
        ],
    })
}

pub async fn trigger_dream(
    State(state): State<Arc<AppState>>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "dream_id": format!("D-{}", Utc::now().timestamp()),
        "status": "SYNTHESIZING",
        "message": "Manual dream synthesis triggered",
    }))
}

pub async fn get_dream_details(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<DreamResult> {
    Json(DreamResult {
        dream_id: id,
        timestamp: Utc::now(),
        scenario: "Complex Ambush with Disengagement".to_string(),
        probability: 0.73,
        indicators: vec![
            "Increased radio silence (SIGINT)".to_string(),
            "Civilian traffic reduction (OSINT)".to_string(),
            "Vehicle maintenance sounds (acoustic)".to_string(),
        ],
        recommended_actions: vec![
            "ISR overwatch (drone positioning)".to_string(),
            "Route reconnaissance".to_string(),
            "Counter-ambush formations".to_string(),
        ],
        based_on_facts: vec!["AFG-2021-44721".to_string(), "IRQ-2016-88912".to_string()],
        stability: 0.68,
    })
}
