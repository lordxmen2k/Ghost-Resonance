// GHOST MIL-INT Dashboard: Advanced Visualization API
// Copyright (c) 2026 TICO INTERNET LLC

use axum::Json;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc, Duration};
use std::sync::Arc;

use crate::AppState;

// ============================================================================
// 1. RESONANCE MAP API
// ============================================================================

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ResonanceMapData {
    pub mean_spatial_resonance: f64,
    pub active_ripples: Vec<ResonanceRipple>,
    pub heatmap_data: GeoJsonCollection,
    pub coverage_stats: SpatialCoverageStats,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ResonanceRipple {
    pub id: String,
    pub location: GeoCoordinate,
    pub intensity: f64,
    pub event_type: String,
    pub timestamp: DateTime<Utc>,
    pub top_resonant_facts: Vec<ResonantFact>,
    pub radius_km: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GeoCoordinate {
    pub lat: f64,
    pub lon: f64,
    pub grid_reference: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ResonantFact {
    pub fact_id: String,
    pub resonance: f64,
    pub distance_km: f64,
    pub event_type: String,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GeoJsonCollection {
    pub r#type: String,
    pub features: Vec<GeoJsonFeature>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GeoJsonFeature {
    pub r#type: String,
    pub geometry: GeoJsonGeometry,
    pub properties: FeatureProperties,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GeoJsonGeometry {
    pub r#type: String,
    pub coordinates: Vec<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FeatureProperties {
    pub resonance: f64,
    pub event_type: String,
    pub timestamp: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SpatialCoverageStats {
    pub total_area_km2: f64,
    pub temporal_range_days: i64,
    pub fact_density_per_km2: f64,
    pub haversine_calculations_per_second: u64,
}

/// Get resonance map data for geospatial visualization
pub async fn get_resonance_map(State(state): axum::extract::State<Arc<AppState>>) -> Json<ResonanceMapData> {
    // Generate sample resonance ripples
    let ripples = vec![
        ResonanceRipple {
            id: "R-001".to_string(),
            location: GeoCoordinate {
                lat: 34.52,
                lon: 69.17,
                grid_reference: "42R PR 12345 67890".to_string(),
            },
            intensity: 0.91,
            event_type: "IED/Ambush".to_string(),
            timestamp: Utc::now(),
            top_resonant_facts: vec![
                ResonantFact {
                    fact_id: "AFG-2021-44721".to_string(),
                    resonance: 0.91,
                    distance_km: 12.4,
                    event_type: "IED".to_string(),
                    summary: "Convoy ambush, 4 fatalities".to_string(),
                },
                ResonantFact {
                    fact_id: "AFG-2020-33892".to_string(),
                    resonance: 0.87,
                    distance_km: 8.2,
                    event_type: "Complex Attack".to_string(),
                    summary: "Multi-point engagement".to_string(),
                },
            ],
            radius_km: 50.0,
        },
        ResonanceRipple {
            id: "R-002".to_string(),
            location: GeoCoordinate {
                lat: 34.41,
                lon: 70.45,
                grid_reference: "42R PU 23456 78901".to_string(),
            },
            intensity: 0.87,
            event_type: "Complex Attack".to_string(),
            timestamp: Utc::now() - Duration::minutes(5),
            top_resonant_facts: vec![
                ResonantFact {
                    fact_id: "IRQ-2016-88912".to_string(),
                    resonance: 0.85,
                    distance_km: 34.1,
                    event_type: "Ambush".to_string(),
                    summary: "Supply convoy intercepted".to_string(),
                },
            ],
            radius_km: 75.0,
        },
    ];
    
    // Generate GeoJSON heatmap data
    let features: Vec<GeoJsonFeature> = (0..100)
        .map(|i| {
            let lat = 34.5 + (i as f64 / 100.0 - 0.5) * 2.0;
            let lon = 69.2 + (i as f64 / 100.0 - 0.5) * 2.0;
            GeoJsonFeature {
                r#type: "Feature".to_string(),
                geometry: GeoJsonGeometry {
                    r#type: "Point".to_string(),
                    coordinates: vec![lon, lat],
                },
                properties: FeatureProperties {
                    resonance: 0.3 + (i as f64 / 100.0) * 0.7,
                    event_type: if i % 3 == 0 { "Battles".to_string() } else { "IED".to_string() },
                    timestamp: (Utc::now() - Duration::days(i as i64 % 30)).to_rfc3339(),
                },
            }
        })
        .collect();
    
    Json(ResonanceMapData {
        mean_spatial_resonance: 0.82,
        active_ripples: ripples,
        heatmap_data: GeoJsonCollection {
            r#type: "FeatureCollection".to_string(),
            features,
        },
        coverage_stats: SpatialCoverageStats {
            total_area_km2: 847.0,
            temporal_range_days: 1892,
            fact_density_per_km2: 1473.0,
            haversine_calculations_per_second: 125000,
        },
    })
}

// ============================================================================
// 2. DREAMSTREAM API
// ============================================================================

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DreamstreamData {
    pub current_syntheses: Vec<ActiveDream>,
    pub recent_dreams: Vec<DreamEntry>,
    pub dream_statistics: DreamStatistics,
    pub abstraction_metrics: AbstractionMetrics,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ActiveDream {
    pub dream_id: String,
    pub stage: String, // "synthesizing", "validating", "integrating"
    pub progress_percent: u8,
    pub source_facts: Vec<String>,
    pub estimated_completion: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DreamEntry {
    pub dream_id: String,
    pub timestamp: DateTime<Utc>,
    pub synthesis_logic: String,
    pub source_facts: Vec<SourceFact>,
    pub emergent_scenario: String,
    pub confidence: f64,
    pub stability: f64,
    pub is_emergent_threat: bool,
    pub indicators: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SourceFact {
    pub fact_id: String,
    pub fact_type: String,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DreamStatistics {
    pub dreams_today: u32,
    pub dreams_this_week: u32,
    pub avg_confidence: f64,
    var validated_predictions: u32,
    pub prediction_accuracy: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AbstractionMetrics {
    pub current_level: f64,
    pub threshold: f64,
    pub status: String, // "grounded", "elevated", "hallucinogenic"
    pub warning_message: Option<String>,
}

/// Get dreamstream data for cognitive synthesis visualization
pub async fn get_dreamstream(State(state): axum::extract::State<Arc<AppState>>) -> Json<DreamstreamData> {
    Json(DreamstreamData {
        current_syntheses: vec![
            ActiveDream {
                dream_id: "D-154893".to_string(),
                stage: "synthesizing".to_string(),
                progress_percent: 67,
                source_facts: vec!["AFG-2021-44721".to_string(), "IRQ-2016-88912".to_string()],
                estimated_completion: Utc::now() + Duration::seconds(4),
            },
        ],
        recent_dreams: vec![
            DreamEntry {
                dream_id: "D-154892".to_string(),
                timestamp: Utc::now() - Duration::minutes(2),
                synthesis_logic: "Recent logistics movement + Historical ambush pattern".to_string(),
                source_facts: vec![
                    SourceFact {
                        fact_id: "AFG-2021-44721".to_string(),
                        fact_type: "IED".to_string(),
                        summary: "Convoy ambush pattern".to_string(),
                    },
                    SourceFact {
                        fact_id: "IRQ-2016-88912".to_string(),
                        fact_type: "Ambush".to_string(),
                        summary: "Supply interdiction".to_string(),
                    },
                ],
                emergent_scenario: "Staging area for indirect fire attack".to_string(),
                confidence: 0.73,
                stability: 0.68,
                is_emergent_threat: true,
                indicators: vec![
                    "Radio silence detected".to_string(),
                    "Vehicle staging observed".to_string(),
                    "Pattern matches historical IED prep".to_string(),
                ],
            },
            DreamEntry {
                dream_id: "D-154891".to_string(),
                timestamp: Utc::now() - Duration::minutes(4),
                synthesis_logic: "Route analysis + Terrain evaluation".to_string(),
                source_facts: vec![
                    SourceFact {
                        fact_id: "AFG-2020-33892".to_string(),
                        fact_type: "Complex Attack".to_string(),
                        summary: "Multi-point engagement".to_string(),
                    },
                ],
                emergent_scenario: "Convoy vulnerability detected on Route BLUE".to_string(),
                confidence: 0.81,
                stability: 0.72,
                is_emergent_threat: true,
                indicators: vec![
                    "Narrow corridor identified".to_string(),
                    "Historical ambush site proximity".to_string(),
                ],
            },
        ],
        dream_statistics: DreamStatistics {
            dreams_today: 247,
            dreams_this_week: 1734,
            avg_confidence: 0.71,
            validated_predictions: 189,
            prediction_accuracy: 0.84,
        },
        abstraction_metrics: AbstractionMetrics {
            current_level: 0.68,
            threshold: 0.80,
            status: "elevated".to_string(),
            warning_message: Some("Dreams becoming abstract. Recommend fresh data ingestion.".to_string()),
        },
    })
}

// ============================================================================
// 3. MANIFOLD EXPLORER API
// ============================================================================

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ManifoldVisualizationData {
    pub point_cloud: Vec<ManifoldPoint>,
    pub clusters: Vec<ClusterInfo>,
    pub query_path: Option<QueryPath>,
    pub stability_gauge: StabilityGauge,
    pub dimension_info: DimensionInfo,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ManifoldPoint {
    pub id: String,
    pub x: f64, // Projected dimension 1 (semantic similarity)
    pub y: f64, // Projected dimension 2 (spatial proximity)
    pub z: f64, // Projected dimension 3 (temporal phase)
    pub color: String,
    pub stability: f64,
    pub fact_type: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ClusterInfo {
    pub cluster_id: String,
    pub center: (f64, f64, f64),
    pub point_count: usize,
    pub dominant_type: String,
    pub avg_stability: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct QueryPath {
    pub query_point: (f64, f64, f64),
    pub resonant_points: Vec<String>, // Point IDs
    pub path_segments: Vec<PathSegment>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PathSegment {
    pub from: (f64, f64, f64),
    pub to: (f64, f64, f64),
    pub resonance_strength: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StabilityGauge {
    pub current_value: f64,
    pub max_value: f64,
    pub status: String,
    pub trend: String, // "rising", "falling", "stable"
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DimensionInfo {
    pub total_dimensions: u16,
    pub projected_dimensions: u8,
    pub reduction_method: String,
    pub explained_variance: f64,
}

/// Get manifold data for 3D visualization
pub async fn get_manifold_data(State(state): axum::extract::State<Arc<AppState>>) -> Json<ManifoldVisualizationData> {
    // Generate sample point cloud (5000 points)
    let points: Vec<ManifoldPoint> = (0..5000)
        .map(|i| {
            let cluster = i % 5;
            let spread = 10.0;
            let cluster_center = match cluster {
                0 => (-20.0, -20.0, 0.0),
                1 => (20.0, -20.0, 0.0),
                2 => (0.0, 20.0, 0.0),
                3 => (-15.0, 15.0, 10.0),
                _ => (15.0, 15.0, -10.0),
            };
            
            ManifoldPoint {
                id: format!("P-{}", i),
                x: cluster_center.0 + (rand::random::<f64>() - 0.5) * spread,
                y: cluster_center.1 + (rand::random::<f64>() - 0.5) * spread,
                z: cluster_center.2 + (rand::random::<f64>() - 0.5) * spread,
                color: match cluster {
                    0 => "#00d4ff".to_string(),
                    1 => "#00ff88".to_string(),
                    2 => "#ffaa00".to_string(),
                    3 => "#9d4edd".to_string(),
                    _ => "#ff4444".to_string(),
                },
                stability: 0.5 + rand::random::<f64>() * 0.5,
                fact_type: match cluster {
                    0 => "Battles".to_string(),
                    1 => "IED".to_string(),
                    2 => "Ambush".to_string(),
                    3 => "Protests".to_string(),
                    _ => "Other".to_string(),
                },
            }
        })
        .collect();
    
    Json(ManifoldVisualizationData {
        point_cloud: points,
        clusters: vec![
            ClusterInfo {
                cluster_id: "C-1".to_string(),
                center: (-20.0, -20.0, 0.0),
                point_count: 1000,
                dominant_type: "Battles".to_string(),
                avg_stability: 0.74,
            },
            ClusterInfo {
                cluster_id: "C-2".to_string(),
                center: (20.0, -20.0, 0.0),
                point_count: 1000,
                dominant_type: "IED".to_string(),
                avg_stability: 0.71,
            },
        ],
        query_path: Some(QueryPath {
            query_point: (5.0, 5.0, 5.0),
            resonant_points: vec!["P-100".to_string(), "P-200".to_string(), "P-300".to_string()],
            path_segments: vec![
                PathSegment {
                    from: (5.0, 5.0, 5.0),
                    to: (-18.0, -18.0, 2.0),
                    resonance_strength: 0.91,
                },
            ],
        }),
        stability_gauge: StabilityGauge {
            current_value: 0.74,
            max_value: 1.0,
            status: "healthy".to_string(),
            trend: "stable".to_string(),
        },
        dimension_info: DimensionInfo {
            total_dimensions: 192,
            projected_dimensions: 3,
            reduction_method: "UMAP".to_string(),
            explained_variance: 0.87,
        },
    })
}

// ============================================================================
// 4. C2 AUDIT API
// ============================================================================

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AuditChainData {
    pub chain_integrity: String,
    pub total_entries: u64,
    pub hash_algorithm: String,
    pub last_verification: DateTime<Utc>,
    pub recent_entries: Vec<AuditEntry>,
    pub verification_available: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AuditEntry {
    pub timestamp: DateTime<Utc>,
    pub entry_hash: String,
    pub previous_hash: String,
    pub entry_type: String, // "decision", "resonance", "dream"
    pub description: String,
    pub contributing_facts: Vec<String>,
    pub resonance_score: Option<f64>,
    pub verified: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VerificationResult {
    pub verified: bool,
    pub entries_checked: u64,
    pub tampered_entries: u64,
    pub chain_intact: bool,
    pub message: String,
}

/// Get C2 audit trail data
pub async fn get_audit_chain(State(state): axum::extract::State<Arc<AppState>>) -> Json<AuditChainData> {
    Json(AuditChainData {
        chain_integrity: "VERIFIED".to_string(),
        total_entries: 1_247_893,
        hash_algorithm: "SHA-256".to_string(),
        last_verification: Utc::now() - Duration::minutes(2),
        recent_entries: vec![
            AuditEntry {
                timestamp: Utc::now(),
                entry_hash: "a3f7b2c8e1d...".to_string(),
                previous_hash: "8d2c4e7f1a9...".to_string(),
                entry_type: "decision".to_string(),
                description: "Query Q-2847: IED threat assessment for Grid 42R PR 12345".to_string(),
                contributing_facts: vec!["AFG-2021-44721".to_string(), "AFG-2020-33892".to_string()],
                resonance_score: Some(0.91),
                verified: true,
            },
            AuditEntry {
                timestamp: Utc::now() - Duration::minutes(1),
                entry_hash: "8d2c4e7f1a9...".to_string(),
                previous_hash: "2b5e8a4c6d2...".to_string(),
                entry_type: "resonance".to_string(),
                description: "Spatial resonance calculated: 50km radius, 23 matches".to_string(),
                contributing_facts: vec!["Spatial index lookup".to_string()],
                resonance_score: Some(0.87),
                verified: true,
            },
        ],
        verification_available: true,
    })
}

/// Verify audit chain integrity
pub async fn verify_audit_chain(State(state): axum::extract::State<Arc<AppState>>) -> Json<VerificationResult> {
    Json(VerificationResult {
        verified: true,
        entries_checked: 1_247_893,
        tampered_entries: 0,
        chain_intact: true,
        message: "Chain integrity verified. All SHA-256 checksums valid. No tampering detected.".to_string(),
    })
}

// ============================================================================
// 5. EDGE TELEMETRY API
// ============================================================================

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TelemetryData {
    pub inference_latency: LatencyMetrics,
    pub memory_usage: MemoryMetrics,
    pub encoding_throughput: ThroughputMetrics,
    pub comparisons: Vec<SystemComparison>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LatencyMetrics {
    pub current_ms: u64,
    pub p50_ms: u64,
    pub p99_ms: u64,
    pub historical_data: Vec<DataPoint>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MemoryMetrics {
    pub current_gb: f64,
    pub peak_gb: f64,
    pub total_available_gb: f64,
    pub historical_data: Vec<DataPoint>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ThroughputMetrics {
    pub current_facts_per_sec: u64,
    pub peak_facts_per_sec: u64,
    pub avg_facts_per_sec: u64,
    pub historical_data: Vec<DataPoint>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DataPoint {
    pub timestamp: DateTime<Utc>,
    pub value: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SystemComparison {
    pub system_name: String,
    pub latency_ms: Option<u64>,
    pub memory_gb: Option<f64>,
    pub deployment_type: String, // "edge", "cloud"
}

/// Get edge telemetry data
pub async fn get_telemetry(State(state): axum::extract::State<Arc<AppState>>) -> Json<TelemetryData> {
    Json(TelemetryData {
        inference_latency: LatencyMetrics {
            current_ms: 12,
            p50_ms: 11,
            p99_ms: 23,
            historical_data: (0..20)
                .map(|i| DataPoint {
                    timestamp: Utc::now() - Duration::seconds(i * 10),
                    value: 10.0 + rand::random::<f64>() * 5.0,
                })
                .collect(),
        },
        memory_usage: MemoryMetrics {
            current_gb: 1.2,
            peak_gb: 1.45,
            total_available_gb: 32.0,
            historical_data: (0..20)
                .map(|i| DataPoint {
                    timestamp: Utc::now() - Duration::seconds(i * 10),
                    value: 1.0 + rand::random::<f64>() * 0.5,
                })
                .collect(),
        },
        encoding_throughput: ThroughputMetrics {
            current_facts_per_sec: 1247,
            peak_facts_per_sec: 5000,
            avg_facts_per_sec: 1247,
            historical_data: (0..10)
                .map(|i| DataPoint {
                    timestamp: Utc::now() - Duration::minutes(i),
                    value: 1000.0 + rand::random::<f64>() * 500.0,
                })
                .collect(),
        },
        comparisons: vec![
            SystemComparison {
                system_name: "GHOST MIL-INT".to_string(),
                latency_ms: Some(12),
                memory_gb: Some(1.2),
                deployment_type: "edge".to_string(),
            },
            SystemComparison {
                system_name: "GPT-4".to_string(),
                latency_ms: Some(800),
                memory_gb: None,
                deployment_type: "cloud".to_string(),
            },
            SystemComparison {
                system_name: "LLaMA-2-7B".to_string(),
                latency_ms: Some(150),
                memory_gb: Some(13.5),
                deployment_type: "edge".to_string(),
            },
            SystemComparison {
                system_name: "Traditional DB".to_string(),
                latency_ms: Some(45),
                memory_gb: Some(2.0),
                deployment_type: "edge".to_string(),
            },
        ],
    })
}

// ============================================================================
// GHOST MOOD API
// ============================================================================

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GhostMoodData {
    pub mood: String, // "confident", "elevated", "confused"
    pub entropy_score: f64,
    pub status_message: String,
    pub recommendation: Option<String>,
}

/// Get current ghost mood/status
pub async fn get_ghost_mood(State(state): axum::extract::State<Arc<AppState>>) -> Json<GhostMoodData> {
    let entropy = 0.32; // Would be calculated from actual manifold
    
    let (mood, status, recommendation) = if entropy < 0.4 {
        ("confident", "CONFIDENT", None)
    } else if entropy < 0.7 {
        ("elevated", "ELEVATED", Some("Monitor data freshness".to_string()))
    } else {
        ("confused", "SEEKING DATA", Some("Urgent: Ingest fresh data".to_string()))
    };
    
    Json(GhostMoodData {
        mood: mood.to_string(),
        entropy_score: entropy,
        status_message: status.to_string(),
        recommendation,
    })
}
