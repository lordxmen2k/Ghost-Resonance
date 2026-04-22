// GHOST MIL-INT: Lifecycle Management - Hibernation & Awakening
// Copyright (c) 2026 TICO INTERNET LLC
//
// This module implements the "Oracle" architecture - GHOST as a
// demand-activated cognitive system rather than a continuously running process.

use std::path::PathBuf;
use std::time::{Duration, Instant};
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use tracing::{info, warn, error, debug};

use crate::intel_manifold::IntelManifold;
use crate::dream_synthesis::DreamLayer;
use crate::c2_audit::AuditLogger;

/// The operational state of GHOST
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum GhostState {
    /// Fully operational, processing queries and generating insights
    Awake { since: DateTime<Utc> },
    
    /// Light sleep - maintains manifold but minimal activity
    /// Wakes quickly on query (< 100ms)
    Dozing { 
        since: DateTime<Utc>,
        wake_triggers: Vec<WakeTrigger>,
    },
    
    /// Deep hibernation - serialized to disk, zero compute
    /// Wake time: 2-5 seconds (reload from checkpoint)
    Hibernating {
        checkpoint_file: PathBuf,
        hibernated_at: DateTime<Utc>,
        reason: HibernationReason,
    },
    
    /// System requires attention - data starvation or critical issue
    SeekingAttention {
        reason: AttentionReason,
        severity: SeverityLevel,
        recommended_action: String,
    },
    
    /// Consolidation cycle - reorganizing manifold, pruning weak memories
    Consolidating {
        progress_percent: u8,
        estimated_completion: DateTime<Utc>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WakeTrigger {
    QueryReceived(String),
    NewDataAvailable { source: String, fact_count: usize },
    ScheduledWake(DateTime<Utc>),
    ExternalAPIRequest(String),
    ManualIntervention(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HibernationReason {
    IdleTimeout { idle_duration_hours: u64 },
    LowQueryVolume { queries_last_24h: usize },
    ResourceOptimization { cost_savings: f64 },
    ScheduledMaintenance,
    ManualCommand,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AttentionReason {
    /// Manifold coverage gaps detected
    KnowledgeGap {
        topic: String,
        confidence: f64,
        coverage_percent: f64,
    },
    
    /// Too many weak memories, need strengthening data
    StabilityCrisis {
        avg_stability: f64,
        threshold: f64,
        at_risk_memories: usize,
    },
    
    /// Dreams becoming too abstract (hallucinogenic drift)
    RealityDrift {
        avg_dream_abstraction: f64,
        last_grounded_fact: DateTime<Utc>,
        days_since_fresh_data: i64,
    },
    
    /// Novel situation detected with low resonance
    UnknownTerritory {
        query: String,
        max_resonance: f64,
        similar_patterns_found: usize,
    },
    
    /// Manifold entropy approaching critical
    EntropicCollapse {
        current_entropy: f64,
        max_safe_entropy: f64,
        estimated_time_to_unusable: Duration,
    },
    
    /// Checksum failures or corruption detected
    IntegrityConcern {
        affected_facts: Vec<String>,
        corruption_type: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SeverityLevel {
    Info,      // Log only, no action required
    Warning,   // Notify operators, continue operating
    Critical,  // Degrade gracefully, request immediate attention
    Fatal,     // Halt operations, preserve state
}

/// Health metrics for the manifold
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifoldHealth {
    pub total_facts: usize,
    pub avg_stability: f64,
    pub median_resonance: f64,
    pub entropy_score: f64,
    pub data_freshness_days: i64,
    pub dream_abstraction_level: f64,
    pub coverage_gaps: Vec<String>,
    pub weak_memories: usize,
    pub corrupted_entries: usize,
}

/// The lifecycle manager - controls GHOST's state transitions
pub struct GhostLifecycle {
    current_state: GhostState,
    last_query_time: Instant,
    last_data_ingestion: DateTime<Utc>,
    query_count_24h: usize,
    checkpoint_path: PathBuf,
    
    // Configuration
    idle_timeout: Duration,
    doze_timeout: Duration,
    min_queries_for_awake: usize,
    max_entropy_threshold: f64,
    min_stability_threshold: f64,
}

impl GhostLifecycle {
    pub fn new(checkpoint_dir: PathBuf) -> Self {
        let checkpoint_path = checkpoint_dir.join("ghost_checkpoint.json");
        
        GhostLifecycle {
            current_state: GhostState::Awake { since: Utc::now() },
            last_query_time: Instant::now(),
            last_data_ingestion: Utc::now(),
            query_count_24h: 0,
            checkpoint_path,
            
            // Tunable parameters
            idle_timeout: Duration::from_secs(3600),        // 1 hour → Doze
            doze_timeout: Duration::from_secs(86400),       // 24 hours → Hibernate
            min_queries_for_awake: 10,                       // < 10 queries/day → Hibernate
            max_entropy_threshold: 0.85,                     // Entropy > 0.85 → Attention
            min_stability_threshold: 0.5,                    // Avg stability < 0.5 → Attention
        }
    }
    
    /// Main lifecycle check - call periodically (every 60 seconds)
    pub async fn check(&mut self, manifold: &IntelManifold) -> Option<StateTransition> {
        debug!("Running lifecycle check...");
        
        // Self-assessment
        let health = self.assess_manifold_health(manifold);
        
        // Check for critical issues first
        if let Some(attention) = self.check_critical_conditions(&health) {
            warn!("GHOST seeking attention: {:?}", attention);
            self.transition_to(GhostState::SeekingAttention {
                reason: attention,
                severity: SeverityLevel::Critical,
                recommended_action: "Review manifold health and provide fresh data".to_string(),
            });
            return Some(StateTransition::RequiresAttention);
        }
        
        // State-appropriate checks
        match &self.current_state {
            GhostState::Awake { .. } => {
                self.check_awake_transitions().await
            }
            GhostState::Dozing { .. } => {
                self.check_doze_transitions().await
            }
            GhostState::Hibernating { .. } => {
                // Nothing to do while hibernating
                None
            }
            GhostState::SeekingAttention { .. } => {
                // Stay in this state until resolved
                Some(StateTransition::AwaitingResolution)
            }
            GhostState::Consolidating { progress_percent, .. } => {
                if *progress_percent >= 100 {
                    self.transition_to(GhostState::Dozing {
                        since: Utc::now(),
                        wake_triggers: vec![WakeTrigger::QueryReceived("any".to_string())],
                    });
                    Some(StateTransition::ConsolidationComplete)
                } else {
                    None
                }
            }
        }
    }
    
    /// Called when a query is received
    pub async fn on_query_received(&mut self) -> Result<(), GhostError> {
        self.last_query_time = Instant::now();
        self.query_count_24h += 1;
        
        match &self.current_state {
            GhostState::Awake { .. } => {
                // Already awake, no action needed
                Ok(())
            }
            GhostState::Dozing { .. } => {
                // Quick wake
                info!("Waking from doze state...");
                self.transition_to(GhostState::Awake { since: Utc::now() });
                Ok(())
            }
            GhostState::Hibernating { checkpoint_file, .. } => {
                // Full restore required
                info!("Restoring from hibernation: {:?}", checkpoint_file);
                // In real implementation: reload manifold from disk
                self.transition_to(GhostState::Awake { since: Utc::now() });
                Ok(())
            }
            GhostState::SeekingAttention { reason, .. } => {
                // Can still answer queries but log warning
                warn!("Answering query while seeking attention: {:?}", reason);
                Ok(())
            }
            GhostState::Consolidating { .. } => {
                // Pause consolidation, answer query
                info!("Pausing consolidation for query...");
                self.transition_to(GhostState::Awake { since: Utc::now() });
                Ok(())
            }
        }
    }
    
    /// Called when new data is available
    pub async fn on_data_available(&mut self, source: &str, fact_count: usize) {
        self.last_data_ingestion = Utc::now();
        
        info!("New data available from {}: {} facts", source, fact_count);
        
        // If hibernating, wake up
        if matches!(self.current_state, GhostState::Hibernating { .. }) {
            info!("Waking from hibernation to ingest new data");
            // In real implementation: reload and ingest
            self.transition_to(GhostState::Awake { since: Utc::now() });
        }
    }
    
    /// Assess manifold health for self-awareness
    fn assess_manifold_health(&self, manifold: &IntelManifold) -> ManifoldHealth {
        // Calculate entropy (simplified)
        let entropy = calculate_manifold_entropy(manifold);
        
        // Dream abstraction (how many levels deep are we dreaming)
        let dream_abstraction = calculate_dream_abstraction(manifold);
        
        // Data freshness
        let freshness = (Utc::now() - self.last_data_ingestion).num_days();
        
        ManifoldHealth {
            total_facts: manifold.len(),
            avg_stability: manifold.average_stability(),
            median_resonance: manifold.median_resonance(),
            entropy_score: entropy,
            data_freshness_days: freshness,
            dream_abstraction_level: dream_abstraction,
            coverage_gaps: manifold.identify_coverage_gaps(),
            weak_memories: manifold.count_weak_memories(self.min_stability_threshold),
            corrupted_entries: manifold.verify_integrity(),
        }
    }
    
    /// Check for conditions that require operator attention
    fn check_critical_conditions(&self, health: &ManifoldHealth) -> Option<AttentionReason> {
        // Entropy approaching collapse
        if health.entropy_score > self.max_entropy_threshold {
            return Some(AttentionReason::EntropicCollapse {
                current_entropy: health.entropy_score,
                max_safe_entropy: self.max_entropy_threshold,
                estimated_time_to_unusable: Duration::from_secs(86400 * 7), // 7 days
            });
        }
        
        // Stability crisis
        if health.avg_stability < self.min_stability_threshold {
            return Some(AttentionReason::StabilityCrisis {
                avg_stability: health.avg_stability,
                threshold: self.min_stability_threshold,
                at_risk_memories: health.weak_memories,
            });
        }
        
        // Reality drift (too long without fresh data)
        if health.data_freshness_days > 30 {
            return Some(AttentionReason::RealityDrift {
                avg_dream_abstraction: health.dream_abstraction_level,
                last_grounded_fact: self.last_data_ingestion,
                days_since_fresh_data: health.data_freshness_days,
            });
        }
        
        // Integrity concerns
        if health.corrupted_entries > 0 {
            return Some(AttentionReason::IntegrityConcern {
                affected_facts: vec![], // Would populate in real implementation
                corruption_type: "Checksum mismatch".to_string(),
            });
        }
        
        None
    }
    
    /// Check transitions from Awake state
    async fn check_awake_transitions(&mut self) -> Option<StateTransition> {
        let idle_time = self.last_query_time.elapsed();
        
        // Too idle → Doze
        if idle_time > self.idle_timeout {
            info!("Idle for {:?}, entering doze state", idle_time);
            self.transition_to(GhostState::Dozing {
                since: Utc::now(),
                wake_triggers: vec![
                    WakeTrigger::QueryReceived("any".to_string()),
                    WakeTrigger::NewDataAvailable { source: "any".to_string(), fact_count: 1 },
                ],
            });
            return Some(StateTransition::EnteredDozing);
        }
        
        // Low query volume → Consolidate then Doze
        if self.query_count_24h < self.min_queries_for_awake {
            info!("Low query volume ({}), starting consolidation", self.query_count_24h);
            self.transition_to(GhostState::Consolidating {
                progress_percent: 0,
                estimated_completion: Utc::now() + chrono::Duration::minutes(10),
            });
            return Some(StateTransition::StartedConsolidation);
        }
        
        None
    }
    
    /// Check transitions from Doze state
    async fn check_doze_transitions(&mut self) -> Option<StateTransition> {
        if let GhostState::Dozing { since, .. } = &self.current_state {
            let doze_duration = Utc::now().signed_duration_since(*since);
            
            // Dozing too long → Hibernate
            if doze_duration.num_seconds() > self.doze_timeout.as_secs() as i64 {
                info!("Doze timeout reached, hibernating...");
                
                // Save checkpoint
                if let Err(e) = self.save_checkpoint().await {
                    error!("Failed to save checkpoint: {}", e);
                    return None;
                }
                
                self.transition_to(GhostState::Hibernating {
                    checkpoint_file: self.checkpoint_path.clone(),
                    hibernated_at: Utc::now(),
                    reason: HibernationReason::IdleTimeout { 
                        idle_duration_hours: doze_duration.num_hours() as u64 
                    },
                });
                
                return Some(StateTransition::EnteredHibernation);
            }
        }
        
        None
    }
    
    /// Save current state to disk for hibernation
    async fn save_checkpoint(&self) -> Result<(), GhostError> {
        // In real implementation: serialize manifold + metadata
        info!("Saving checkpoint to {:?}", self.checkpoint_path);
        Ok(())
    }
    
    /// Transition to new state with logging
    fn transition_to(&mut self, new_state: GhostState) {
        info!("State transition: {:?} → {:?}", self.current_state, new_state);
        self.current_state = new_state;
    }
    
    /// Get current state
    pub fn current_state(&self) -> &GhostState {
        &self.current_state
    }
    
    /// Get human-readable status
    pub fn status_report(&self) -> String {
        match &self.current_state {
            GhostState::Awake { since } => {
                let duration = Utc::now().signed_duration_since(*since);
                format!("AWAKE for {} hours | Queries today: {}", 
                    duration.num_hours(), self.query_count_24h)
            }
            GhostState::Dozing { since, .. } => {
                let duration = Utc::now().signed_duration_since(*since);
                format!("DOZING for {} minutes | Wake on query", duration.num_minutes())
            }
            GhostState::Hibernating { hibernated_at, reason, .. } => {
                let duration = Utc::now().signed_duration_since(*hibernated_at);
                format!("HIBERNATING for {} hours | Reason: {:?}", 
                    duration.num_hours(), reason)
            }
            GhostState::SeekingAttention { reason, severity, .. } => {
                format!("⚠️ SEEKING ATTENTION | {:?} | Severity: {:?}", reason, severity)
            }
            GhostState::Consolidating { progress_percent, .. } => {
                format!("🔄 CONSOLIDATING | {}% complete", progress_percent)
            }
        }
    }
}

#[derive(Debug)]
pub enum StateTransition {
    EnteredDozing,
    EnteredHibernation,
    StartedConsolidation,
    ConsolidationComplete,
    RequiresAttention,
    AwaitingResolution,
}

#[derive(Debug)]
pub enum GhostError {
    CheckpointFailed(String),
    RestoreFailed(String),
    InvalidStateTransition(String),
}

impl std::fmt::Display for GhostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GhostError::CheckpointFailed(s) => write!(f, "Checkpoint failed: {}", s),
            GhostError::RestoreFailed(s) => write!(f, "Restore failed: {}", s),
            GhostError::InvalidStateTransition(s) => write!(f, "Invalid transition: {}", s),
        }
    }
}

impl std::error::Error for GhostError {}

// Helper functions (simplified for illustration)
fn calculate_manifold_entropy(manifold: &IntelManifold) -> f64 {
    // Simplified entropy calculation
    // In real implementation: Shannon entropy of resonance distribution
    let avg_resonance = manifold.average_resonance();
    1.0 - avg_resonance
}

fn calculate_dream_abstraction(manifold: &IntelManifold) -> f64 {
    // How many levels deep are dreams?
    // In real implementation: recursive dream depth analysis
    manifold.dream_count() as f64 / manifold.len().max(1) as f64
}

// Placeholder implementations for IntelManifold methods
pub trait ManifoldMetrics {
    fn len(&self) -> usize;
    fn average_stability(&self) -> f64;
    fn median_resonance(&self) -> f64;
    fn average_resonance(&self) -> f64;
    fn identify_coverage_gaps(&self) -> Vec<String>;
    fn count_weak_memories(&self, threshold: f64) -> usize;
    fn verify_integrity(&self) -> usize;
    fn dream_count(&self) -> usize;
}

impl ManifoldMetrics for IntelManifold {
    fn len(&self) -> usize { 1000 } // Placeholder
    fn average_stability(&self) -> f64 { 0.74 }
    fn median_resonance(&self) -> f64 { 0.68 }
    fn average_resonance(&self) -> f64 { 0.65 }
    fn identify_coverage_gaps(&self) -> Vec<String> { vec![] }
    fn count_weak_memories(&self, _threshold: f64) -> usize { 100 }
    fn verify_integrity(&self) -> usize { 0 }
    fn dream_count(&self) -> usize { 47 }
}
