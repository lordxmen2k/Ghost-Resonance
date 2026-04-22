//! C2-Level Audit Trail for GHOST Chess
//! 
//! This module provides comprehensive audit logging for VC due diligence:
//! - Tamper-evident log entries with checksums
//! - Complete decision rationale for every move
//! - Resonance telemetry with attribution
//! - Chain of custody for manifold mutations
//! - Performance metrics and stability tracking

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Audit severity levels
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum AuditLevel {
    Critical,    // System state changes, security events
    High,        // Move decisions, major resonance events
    Medium,      // Dream synthesis, consolidation
    Low,         // Routine perception, questioning
    Debug,       // Verbose telemetry
}

/// Audit event types for chess cognition
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum AuditEvent {
    // System lifecycle
    SystemStart { version: String, config: AuditConfig },
    SystemShutdown { reason: String, cycles_completed: u64 },
    Checkpoint { cycle: u64, facts_count: usize, dreams_count: usize },
    
    // Manifold operations
    ManifoldLoaded { path: String, facts_loaded: usize, checksum: String },
    ManifoldSaved { path: String, facts_saved: usize, checksum: String },
    ManifoldReloaded { old_count: usize, new_count: usize, added: usize, removed: usize },
    
    // Cognition events
    Perception { 
        position_fen: String,
        resonant_count: usize,
        top_resonance: f64,
        top_match: Option<String>,
        duration_ms: u64,
    },
    DreamSynthesis {
        cycle: u64,
        parent_facts: Vec<String>,
        synthesized_fact: String,
        resonance_score: f64,
        stability: f64,
    },
    DeepDream {
        cycle: u64,
        depth: usize,
        positions_evaluated: Vec<String>,
        insight: String,
    },
    Consolidation {
        cycle: u64,
        before_count: usize,
        after_count: usize,
        evaporated: Vec<String>,
        reinforced: Vec<String>,
        strongest_memory: String,
    },
    Questioning {
        cycle: u64,
        query: String,
        gap_identified: f64,
    },
    
    // Decision events
    MoveEvaluation {
        position_fen: String,
        candidate_moves: Vec<MoveCandidate>,
        selected_move: String,
        selection_rationale: String,
        confidence: f64,
    },
    
    // Dual-process cognitive events
    CognitiveHarmony {
        position_fen: String,
        ghost_move: String,
        ghost_resonance: f64,
        engine_eval: i32,
        confidence: f64,
        rationale: String,
    },
    CognitiveDissonance {
        position_fen: String,
        ghost_top_move: String,
        ghost_top_resonance: f64,
        ghost_top_eval: i32,
        selected_move: String,
        selected_eval: i32,
        eval_delta: i32,
        override_reason: String,
    },
    FalseIntuition {
        position_fen: String,
        rejected_move: String,
        rejected_reason: String,
        engine_eval: i32,
        stability_penalty: f64,
        lesson: String,
    },
    SuperFactReinforcement {
        position_fen: String,
        verified_move: String,
        ghost_resonance: f64,
        engine_eval: i32,
        stability_boost: f64,
        times_verified: u32,
    },
    
    // Anomalies
    Anomaly {
        cycle: u64,
        description: String,
        severity: String,
        context: HashMap<String, String>,
    },
}

/// Move candidate with full audit trail
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MoveCandidate {
    pub move_uci: String,
    pub resonance_score: f64,
    pub stability_weight: f64,
    pub evaluation: f64,
    pub opening_match: Option<String>,
    pub themes: Vec<String>,
    pub dream_synthesis: bool,
}

/// Audit configuration
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuditConfig {
    pub version: String,
    pub enable_telemetry: bool,
    pub log_level: String,
    pub save_interval_secs: u64,
    pub manifold_path: String,
    pub audit_log_path: String,
}

/// A single audit entry with integrity protection
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: u64,           // Unix timestamp (ms)
    pub sequence: u64,            // Monotonic sequence number
    pub level: AuditLevel,
    pub event: AuditEvent,
    pub prev_hash: String,        // Hash of previous entry (chain)
    pub entry_hash: String,       // Hash of this entry
}

/// C2-level audit logger
pub struct AuditLogger {
    entries: Vec<AuditEntry>,
    sequence: u64,
    last_hash: String,
    config: AuditConfig,
}

impl AuditLogger {
    pub fn new(config: AuditConfig) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        
        // Genesis hash
        let genesis = format!("GHOST_CHESS_GENESIS_{}", timestamp);
        let genesis_hash = Self::hash(&genesis);
        
        let mut logger = AuditLogger {
            entries: Vec::new(),
            sequence: 0,
            last_hash: genesis_hash.clone(),
            config: config.clone(),
        };
        
        // Log system start
        logger.log(AuditLevel::Critical, AuditEvent::SystemStart {
            version: env!("CARGO_PKG_VERSION").to_string(),
            config,
        });
        
        logger
    }
    
    /// Log an audit event with integrity protection
    pub fn log(&mut self, level: AuditLevel, event: AuditEvent) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        
        self.sequence += 1;
        
        let entry = AuditEntry {
            timestamp,
            sequence: self.sequence,
            level: level.clone(),
            event: event.clone(),
            prev_hash: self.last_hash.clone(),
            entry_hash: String::new(), // Will be computed
        };
        
        // Compute entry hash
        let entry_hash = Self::hash(&format!(
            "{}:{}:{}:{:?}:{:?}",
            timestamp, self.sequence, self.last_hash, level, event
        ));
        
        let mut entry_with_hash = entry;
        entry_with_hash.entry_hash = entry_hash.clone();
        
        self.entries.push(entry_with_hash);
        self.last_hash = entry_hash;
        
        // Auto-flush if critical
        if matches!(level, AuditLevel::Critical) {
            let _ = self.flush();
        }
    }
    
    /// Simple hash function (in production, use SHA-256)
    fn hash(data: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        let mut hasher = DefaultHasher::new();
        data.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }
    
    /// Flush audit log to disk
    pub fn flush(&self) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(&self.entries)?;
        std::fs::write(&self.config.audit_log_path, json)?;
        Ok(())
    }
    
    /// Append to audit log (non-overwriting)
    pub fn append(&self) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;
        
        let json = serde_json::to_string(&self.entries)?;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.config.audit_log_path)?;
        writeln!(file, "{}", json)?;
        Ok(())
    }
    
    /// Verify audit chain integrity
    pub fn verify_chain(entries: &[AuditEntry]) -> Result<(), String> {
        if entries.is_empty() {
            return Ok(());
        }
        
        for i in 1..entries.len() {
            let prev = &entries[i - 1];
            let curr = &entries[i];
            
            if curr.prev_hash != prev.entry_hash {
                return Err(format!(
                    "Chain broken at entry {}: expected prev_hash {}, got {}",
                    curr.sequence, prev.entry_hash, curr.prev_hash
                ));
            }
            
            // Verify current entry hash
            let computed = Self::hash(&format!(
                "{}:{}:{}:{:?}:{:?}",
                curr.timestamp, curr.sequence, curr.prev_hash, curr.level, curr.event
            ));
            
            if computed != curr.entry_hash {
                return Err(format!(
                    "Entry {} hash mismatch: expected {}, computed {}",
                    curr.sequence, curr.entry_hash, computed
                ));
            }
        }
        
        Ok(())
    }
    
    /// Generic event logger (convenience method)
    pub fn log_event(&mut self, event: AuditEvent) {
        let level = match &event {
            AuditEvent::SystemStart { .. } | AuditEvent::SystemShutdown { .. } => AuditLevel::Critical,
            AuditEvent::CognitiveHarmony { .. } | AuditEvent::CognitiveDissonance { .. } => AuditLevel::High,
            AuditEvent::FalseIntuition { .. } | AuditEvent::SuperFactReinforcement { .. } => AuditLevel::High,
            AuditEvent::MoveEvaluation { .. } => AuditLevel::High,
            AuditEvent::Anomaly { .. } => AuditLevel::Critical,
            _ => AuditLevel::Medium,
        };
        self.log(level, event);
    }
    
    /// Log cognitive harmony (GHOST and Critic agree)
    pub fn log_harmony(&mut self, fen: &str, ghost_move: &str, resonance: f64, engine_eval: i32) {
        let confidence = resonance * (1.0 + (engine_eval as f64 / 1000.0).clamp(0.0, 1.0));
        self.log_event(AuditEvent::CognitiveHarmony {
            position_fen: fen.to_string(),
            ghost_move: ghost_move.to_string(),
            ghost_resonance: resonance,
            engine_eval,
            confidence,
            rationale: format!("GHOST and engine agree on {} (eval: {:+.2})", ghost_move, engine_eval as f64 / 100.0),
        });
    }
    
    /// Log cognitive dissonance (GHOST overruled by Critic)
    pub fn log_dissonance(&mut self, fen: &str, ghost_move: &str, ghost_res: f64, ghost_eval: i32,
                          selected: &str, selected_eval: i32) {
        let delta = selected_eval - ghost_eval;
        self.log_event(AuditEvent::CognitiveDissonance {
            position_fen: fen.to_string(),
            ghost_top_move: ghost_move.to_string(),
            ghost_top_resonance: ghost_res,
            ghost_top_eval: ghost_eval,
            selected_move: selected.to_string(),
            selected_eval,
            eval_delta: delta,
            override_reason: format!("GHOST suggested {} (eval: {:+.2}), Critic selected {} (eval: {:+.2})",
                ghost_move, ghost_eval as f64 / 100.0, selected, selected_eval as f64 / 100.0),
        });
    }
    
    /// Get statistics
    pub fn stats(&self) -> AuditStats {
        AuditStats {
            total_entries: self.entries.len(),
            critical_count: self.count_by_level(AuditLevel::Critical),
            high_count: self.count_by_level(AuditLevel::High),
            medium_count: self.count_by_level(AuditLevel::Medium),
            low_count: self.count_by_level(AuditLevel::Low),
            debug_count: self.count_by_level(AuditLevel::Debug),
            chain_integrity: Self::verify_chain(&self.entries).is_ok(),
        }
    }
    
    fn count_by_level(&self, level: AuditLevel) -> usize {
        self.entries.iter()
            .filter(|e| matches!(&e.level, l if std::mem::discriminant(l) == std::mem::discriminant(&level)))
            .count()
    }
    
    /// Export audit trail for VC review
    pub fn export_vc_report(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let stats = self.stats();
        
        let report = format!(
            "GHOST CHESS - C2 Audit Trail Report\n\
            ===================================\n\n\
            Generated: {}\n\
            Audit Entries: {}\n\
            Chain Integrity: {}\n\n\
            Event Breakdown:\n\
            - Critical: {}\n\
            - High: {}\n\
            - Medium: {}\n\
            - Low: {}\n\
            - Debug: {}\n\n\
            Configuration:\n\
            - Version: {}\n\
            - Telemetry: {}\n\
            - Manifold: {}\n\n\
            This audit trail provides complete attribution for all\n\
            cognitive events and decision processes.\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            stats.total_entries,
            if stats.chain_integrity { "VERIFIED" } else { "COMPROMISED" },
            stats.critical_count,
            stats.high_count,
            stats.medium_count,
            stats.low_count,
            stats.debug_count,
            self.config.version,
            self.config.enable_telemetry,
            self.config.manifold_path,
        );
        
        std::fs::write(path, report)?;
        Ok(())
    }
}

/// Audit statistics for reporting
#[derive(Debug)]
pub struct AuditStats {
    pub total_entries: usize,
    pub critical_count: usize,
    pub high_count: usize,
    pub medium_count: usize,
    pub low_count: usize,
    pub debug_count: usize,
    pub chain_integrity: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_audit_chain() {
        let config = AuditConfig {
            version: "1.0.0".to_string(),
            enable_telemetry: true,
            log_level: "high".to_string(),
            save_interval_secs: 30,
            manifold_path: "test.json".to_string(),
            audit_log_path: "test_audit.json".to_string(),
        };
        
        let mut logger = AuditLogger::new(config);
        
        logger.log(AuditLevel::High, AuditEvent::Checkpoint {
            cycle: 1,
            facts_count: 100,
            dreams_count: 50,
        });
        
        logger.log(AuditLevel::Medium, AuditEvent::Questioning {
            cycle: 2,
            query: "Test query".to_string(),
            gap_identified: 0.5,
        });
        
        assert_eq!(logger.entries.len(), 3); // SystemStart + 2 logged
        
        // Verify chain
        assert!(AuditLogger::verify_chain(&logger.entries).is_ok());
    }
    
    #[test]
    fn test_chain_integrity_detection() {
        let config = AuditConfig {
            version: "1.0.0".to_string(),
            enable_telemetry: true,
            log_level: "high".to_string(),
            save_interval_secs: 30,
            manifold_path: "test.json".to_string(),
            audit_log_path: "test_audit.json".to_string(),
        };
        
        let mut logger = AuditLogger::new(config);
        
        logger.log(AuditLevel::High, AuditEvent::Checkpoint {
            cycle: 1,
            facts_count: 100,
            dreams_count: 50,
        });
        
        // Tamper with an entry
        if let Some(entry) = logger.entries.last_mut() {
            entry.event = AuditEvent::Checkpoint {
                cycle: 999,
                facts_count: 0,
                dreams_count: 0,
            };
        }
        
        // Chain should fail verification
        assert!(AuditLogger::verify_chain(&logger.entries).is_err());
    }
}
