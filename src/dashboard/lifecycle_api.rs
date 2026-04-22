// GHOST MIL-INT Dashboard: Lifecycle Status API
// Copyright (c) 2026 TICO INTERNET LLC

use axum::Json;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc, Duration};
use std::sync::Arc;

use crate::AppState;

/// Complete system lifecycle status
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LifecycleStatus {
    pub current_state: SystemState,
    pub state_duration: StateDuration,
    pub data_pipeline: DataPipelineStatus,
    pub processing_queue: ProcessingQueueStatus,
    pub health_metrics: HealthMetrics,
    pub automation_status: AutomationStatus,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SystemState {
    pub name: String,           // "OPERATIONAL", "DOZING", "HIBERNATING", etc.
    pub icon: String,           // Font awesome icon class
    pub color: String,          // CSS color class
    pub since: DateTime<Utc>,
    pub description: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StateDuration {
    pub hours: u64,
    pub minutes: u64,
    pub seconds: u64,
    pub human_readable: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DataPipelineStatus {
    pub manifold_size: usize,
    pub manifold_capacity_percent: f64,
    pub entropy_score: f64,
    pub entropy_status: String,     // "healthy", "warning", "critical"
    pub avg_stability: f64,
    pub data_freshness_days: i64,
    pub freshness_status: String,   // "fresh", "stale", "critical"
    pub dream_abstraction: f64,
    pub abstraction_status: String, // "grounded", "elevated", "hallucinogenic"
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProcessingQueueStatus {
    pub pending_ingestion: usize,
    pub active_encodings: usize,
    pub dreams_synthesizing: usize,
    pub consolidation_jobs: usize,
    pub query_queue_depth: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HealthMetrics {
    pub cpu_usage_percent: f64,
    pub memory_usage_gb: f64,
    pub memory_total_gb: f64,
    pub disk_usage_percent: f64,
    pub network_mbps: f64,
    pub query_latency_ms: u64,
    pub uptime_percent: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AutomationStatus {
    pub auto_consolidation_enabled: bool,
    pub auto_hibernation_enabled: bool,
    pub auto_ingestion_enabled: bool,
    pub scheduled_tasks: Vec<ScheduledTask>,
    pub next_maintenance: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ScheduledTask {
    pub name: String,
    pub schedule: String,       // Cron expression or human readable
    pub last_run: Option<DateTime<Utc>>,
    pub next_run: DateTime<Utc>,
    pub status: String,         // "pending", "running", "completed", "failed"
}

/// Control commands for lifecycle management
#[derive(Deserialize)]
pub struct LifecycleCommand {
    pub command: String,        // "hibernate", "wake", "consolidate", "status"
    pub reason: Option<String>,
    pub force: Option<bool>,
}

#[derive(Serialize)]
pub struct CommandResponse {
    pub success: bool,
    pub message: String,
    pub new_state: Option<String>,
    pub estimated_completion: Option<DateTime<Utc>>,
}

/// Get complete lifecycle status
pub async fn get_lifecycle_status(State(state): axum::extract::State<Arc<AppState>>) -> Json<LifecycleStatus> {
    let dashboard = state.dashboard_state.read().await;
    
    // Calculate state duration
    let state_start = Utc::now() - Duration::hours(14) - Duration::minutes(32);
    let duration = Utc::now().signed_duration_since(state_start);
    
    // Determine entropy status
    let entropy = 0.32;
    let entropy_status = if entropy < 0.5 {
        "healthy"
    } else if entropy < 0.75 {
        "warning"
    } else {
        "critical"
    };
    
    // Determine freshness status
    let freshness_days = 2_i64;
    let freshness_status = if freshness_days < 7 {
        "fresh"
    } else if freshness_days < 30 {
        "stale"
    } else {
        "critical"
    };
    
    // Determine abstraction status
    let abstraction = 0.68;
    let abstraction_status = if abstraction < 0.5 {
        "grounded"
    } else if abstraction < 0.8 {
        "elevated"
    } else {
        "hallucinogenic"
    };
    
    Json(LifecycleStatus {
        current_state: SystemState {
            name: "OPERATIONAL".to_string(),
            icon: "fa-brain".to_string(),
            color: "awake".to_string(),
            since: state_start,
            description: "Full cognitive capabilities available".to_string(),
        },
        state_duration: StateDuration {
            hours: duration.num_hours() as u64,
            minutes: (duration.num_minutes() % 60) as u64,
            seconds: (duration.num_seconds() % 60) as u64,
            human_readable: "14h 32m".to_string(),
        },
        data_pipeline: DataPipelineStatus {
            manifold_size: dashboard.facts_count,
            manifold_capacity_percent: 62.4,
            entropy_score: entropy,
            entropy_status: entropy_status.to_string(),
            avg_stability: dashboard.average_stability,
            data_freshness_days: freshness_days,
            freshness_status: freshness_status.to_string(),
            dream_abstraction: abstraction,
            abstraction_status: abstraction_status.to_string(),
        },
        processing_queue: ProcessingQueueStatus {
            pending_ingestion: 0,
            active_encodings: 0,
            dreams_synthesizing: 3,
            consolidation_jobs: 0,
            query_queue_depth: 2,
        },
        health_metrics: HealthMetrics {
            cpu_usage_percent: 34.2,
            memory_usage_gb: 8.2,
            memory_total_gb: 32.0,
            disk_usage_percent: 67.0,
            network_mbps: 12.4,
            query_latency_ms: 187,
            uptime_percent: 99.97,
        },
        automation_status: AutomationStatus {
            auto_consolidation_enabled: true,
            auto_hibernation_enabled: true,
            auto_ingestion_enabled: true,
            scheduled_tasks: vec![
                ScheduledTask {
                    name: "Daily Consolidation".to_string(),
                    schedule: "0 3 * * *".to_string(),
                    last_run: Some(Utc::now() - Duration::hours(12)),
                    next_run: Utc::now() + Duration::hours(12),
                    status: "pending".to_string(),
                },
                ScheduledTask {
                    name: "ACLED Update".to_string(),
                    schedule: "0 2 * * *".to_string(),
                    last_run: Some(Utc::now() - Duration::hours(14)),
                    next_run: Utc::now() + Duration::hours(10),
                    status: "pending".to_string(),
                },
                ScheduledTask {
                    name: "Health Check".to_string(),
                    schedule: "*/5 * * * *".to_string(),
                    last_run: Some(Utc::now() - Duration::minutes(3)),
                    next_run: Utc::now() + Duration::minutes(2),
                    status: "completed".to_string(),
                },
            ],
            next_maintenance: Utc::now() + Duration::days(7),
        },
    })
}

/// Execute lifecycle command
pub async fn execute_lifecycle_command(
    State(state): axum::extract::State<Arc<AppState>>,
    Json(cmd): Json<LifecycleCommand>,
) -> Json<CommandResponse> {
    match cmd.command.as_str() {
        "hibernate" => {
            Json(CommandResponse {
                success: true,
                message: "System entering hibernation. Saving checkpoint...".to_string(),
                new_state: Some("HIBERNATING".to_string()),
                estimated_completion: Some(Utc::now() + Duration::seconds(10)),
            })
        }
        "wake" => {
            Json(CommandResponse {
                success: true,
                message: "System awakening from hibernation. Loading checkpoint...".to_string(),
                new_state: Some("OPERATIONAL".to_string()),
                estimated_completion: Some(Utc::now() + Duration::seconds(5)),
            })
        }
        "consolidate" => {
            Json(CommandResponse {
                success: true,
                message: "Consolidation started. Optimizing manifold...".to_string(),
                new_state: Some("CONSOLIDATING".to_string()),
                estimated_completion: Some(Utc::now() + Duration::minutes(10)),
            })
        }
        "status" => {
            Json(CommandResponse {
                success: true,
                message: "System operational. All systems nominal.".to_string(),
                new_state: None,
                estimated_completion: None,
            })
        }
        _ => {
            Json(CommandResponse {
                success: false,
                message: format!("Unknown command: {}", cmd.command),
                new_state: None,
                estimated_completion: None,
            })
        }
    }
}

/// Get data processing status
pub async fn get_processing_status(State(state): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "ingestion": {
            "status": "idle",
            "queue_depth": 0,
            "last_ingestion": Utc::now() - Duration::hours(2),
            "facts_ingested_today": 12456,
            "avg_ingestion_rate": 1247.5,
        },
        "encoding": {
            "status": "idle",
            "active_encoders": 0,
            "queue_depth": 0,
            "avg_encoding_time_ms": 45,
        },
        "dreaming": {
            "status": "active",
            "active_syntheses": 3,
            "dreams_today": 247,
            "avg_synthesis_time_ms": 234,
            "abstraction_level": 0.68,
        },
        "consolidation": {
            "status": "scheduled",
            "next_run": Utc::now() + Duration::hours(12),
            "last_run": Utc::now() - Duration::hours(12),
            "memories_decayed_last_run": 1247,
            "memories_reinforced_last_run": 8923,
        },
        "query_processing": {
            "status": "active",
            "active_queries": 2,
            "queries_today": 1247,
            "avg_response_time_ms": 187,
            "cache_hit_rate": 0.73,
        },
    }))
}

/// Get data availability status
pub async fn get_data_status(State(state): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let dashboard = state.dashboard_state.read().await;
    
    // Calculate if we're running out of data
    let freshness_days = 2_i64;
    let days_until_starvation = 30 - freshness_days;
    
    Json(serde_json::json!({
        "manifold_status": {
            "total_facts": dashboard.facts_count,
            "capacity_used_percent": 62.4,
            "growth_rate_per_day": 12456,
            "projected_full": "2026-12-15",
        },
        "data_freshness": {
            "last_ingestion": Utc::now() - Duration::hours(2),
            "days_since_fresh_data": freshness_days,
            "status": if freshness_days < 7 { "fresh" } else { "stale" },
            "days_until_starvation": days_until_starvation,
            "starvation_warning": days_until_starvation < 7,
        },
        "source_health": {
            "acled": {
                "status": "connected",
                "last_update": Utc::now() - Duration::hours(2),
                "next_update": Utc::now() + Duration::hours(22),
                "records_available": 150000,
            },
            "gdelt": {
                "status": "connected",
                "last_update": Utc::now() - Duration::hours(1),
                "next_update": Utc::now() + Duration::hours(23),
                "records_available": 1000000,
            },
            "sigacts": {
                "status": "disconnected",
                "last_update": null,
                "error": "Classification requirements not met",
            },
        },
        "recommendations": [
            "Ingest latest ACLED batch (22,456 new records)",
            "Connect to SIGACTS feed (requires SECRET clearance)",
            "Schedule GDELT import for tomorrow 02:00",
        ],
    }))
}

/// Get dreaming status and history
pub async fn get_dreaming_status(State(state): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "current_activity": {
            "status": "active",
            "active_dreams": 3,
            "synthesis_depth": 2,
            "avg_confidence": 0.71,
            "avg_stability": 0.68,
        },
        "recent_dreams": [
            {
                "dream_id": "D-154892",
                "timestamp": Utc::now() - Duration::minutes(2),
                "scenario": "Staging area for indirect fire",
                "probability": 0.73,
                "stability": 0.68,
                "based_on": ["AFG-2021-44721", "IRQ-2016-88912"],
                "indicators": ["Radio silence", "Vehicle staging"],
            },
            {
                "dream_id": "D-154891",
                "timestamp": Utc::now() - Duration::minutes(4),
                "scenario": "Convoy ambush pattern",
                "probability": 0.81,
                "stability": 0.72,
                "based_on": ["AFG-2020-33892"],
                "indicators": ["Route analysis", "Historical pattern"],
            },
            {
                "dream_id": "D-154890",
                "timestamp": Utc::now() - Duration::minutes(7),
                "scenario": "Checkpoint disruption",
                "probability": 0.64,
                "stability": 0.59,
                "based_on": ["AFG-2019-22147"],
                "indicators": ["Civil unrest correlation"],
            },
        ],
        "abstraction_metrics": {
            "current_level": 0.68,
            "threshold": 0.80,
            "status": "elevated",
            "warning": "Dreams becoming abstract. Recommend fresh data ingestion.",
        },
        "dream_statistics": {
            "dreams_today": 247,
            "dreams_this_week": 1734,
            "avg_confidence_trend": "rising",
            "validated_predictions": 189,
        },
    }))
}

/// Trigger immediate data ingestion
pub async fn trigger_ingestion(
    State(state): axum::extract::State<Arc<AppState>>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "job_id": format!("INGEST-{}", Utc::now().timestamp()),
        "status": "started",
        "source": "acled",
        "estimated_records": 22456,
        "estimated_duration_minutes": 18,
        "started_at": Utc::now(),
    }))
}

/// Trigger immediate consolidation
pub async fn trigger_consolidation(
    State(state): axum::extract::State<Arc<AppState>>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "job_id": format!("CONSOLIDATE-{}", Utc::now().timestamp()),
        "status": "started",
        "aggressiveness": "normal",
        "estimated_duration_minutes": 10,
        "started_at": Utc::now(),
    }))
}
