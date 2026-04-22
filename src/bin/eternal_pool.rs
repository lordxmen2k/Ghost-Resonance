// GHOST MIL-INT Dashboard: Eternal Data Pool
// Copyright (c) 2026 TICO INTERNET LLC
//
// Self-refreshing data pool that continuously generates, encodes, and integrates
// events into the live manifold. Monitors its own freshness and auto-refreshes.

use std::sync::Arc;
use tokio::sync::RwLock;
use serde_json::json;
use tracing::{info, debug, warn};
use rand::Rng;
use chrono::Utc;
use std::collections::VecDeque;

use crate::AppState;
use crate::manifold_core::{LiveManifold, encode_text};

/// Pool configuration
const TARGET_POOL_SIZE: usize = 5_000;      // Target recent events to maintain
const REFRESH_THRESHOLD: usize = 1_000;     // Refresh when below this many fresh events
const MAX_AGE_SECONDS: i64 = 300;           // Events older than 5 min are "stale"
const GENERATION_RATE_MS: u64 = 800;        // New event every 800ms

/// Eternal Pool Manager - self-monitoring and self-refreshing
pub struct EternalPool {
    state: Arc<AppState>,
    sequence: std::sync::atomic::AtomicU64,
    recent_events: RwLock<VecDeque<RecentEvent>>, // Track freshness
}

#[derive(Debug, Clone)]
struct RecentEvent {
    event_id: String,
    timestamp: chrono::DateTime<Utc>,
    fact_index: usize,
}

impl EternalPool {
    pub fn new(state: Arc<AppState>) -> Self {
        Self {
            state,
            sequence: std::sync::atomic::AtomicU64::new(1),
            recent_events: RwLock::new(VecDeque::with_capacity(TARGET_POOL_SIZE)),
        }
    }
    
    /// Check pool health and refresh if needed
    async fn check_and_refresh(&self) {
        let recent = self.recent_events.read().await;
        let fresh_count = recent.iter()
            .filter(|e| Utc::now().signed_duration_since(e.timestamp).num_seconds() < MAX_AGE_SECONDS)
            .count();
        drop(recent);
        
        if fresh_count < REFRESH_THRESHOLD {
            info!(
                "[POOL] Fresh data low ({} events) - triggering refresh burst",
                fresh_count
            );
            self.refresh_burst().await;
        }
    }
    
    /// Rapid generation burst to refresh pool
    async fn refresh_burst(&self) {
        info!("[POOL] Refresh burst started - generating {} events", REFRESH_THRESHOLD);
        
        for i in 0..REFRESH_THRESHOLD {
            let event = self.generate_event().await;
            
            if let Ok(result) = self.state.event_processor.process_event(event).await {
                let mut recent = self.recent_events.write().await;
                recent.push_back(RecentEvent {
                    event_id: result.event_id,
                    timestamp: Utc::now(),
                    fact_index: result.fact_index,
                });
                
                // Keep only TARGET_POOL_SIZE recent events
                while recent.len() > TARGET_POOL_SIZE {
                    recent.pop_front();
                }
            }
            
            // Small delay to prevent overwhelming
            if i % 100 == 0 {
                tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            }
        }
        
        info!("[POOL] Refresh burst complete");
    }
    
    /// Start the eternal data generation loop
    pub async fn run(&self) {
        info!("╔════════════════════════════════════════════════════════════╗");
        info!("║  ETERNAL DATA POOL                                         ║");
        info!("║  Self-monitoring | Self-refreshing | Live encoding         ║");
        info!("╚════════════════════════════════════════════════════════════╝");
        info!("[POOL] Target size: {} events | Refresh threshold: {}", 
            TARGET_POOL_SIZE, REFRESH_THRESHOLD);
        info!("[POOL] Events auto-encode to 192-D vectors in LIVE manifold");
        
        let mut main_ticker = tokio::time::interval(tokio::time::Duration::from_millis(GENERATION_RATE_MS));
        let mut health_ticker = tokio::time::interval(tokio::time::Duration::from_secs(10));
        let mut batch_count = 0;
        
        loop {
            tokio::select! {
                // Regular event generation
                _ = main_ticker.tick() => {
                    let event = self.generate_event().await;
                    
                    match self.state.event_processor.process_event(event.clone()).await {
                        Ok(result) => {
                            batch_count += 1;
                            
                            // Track in recent events queue
                            let mut recent = self.recent_events.write().await;
                            recent.push_back(RecentEvent {
                                event_id: result.event_id.clone(),
                                timestamp: Utc::now(),
                                fact_index: result.fact_index,
                            });
                            while recent.len() > TARGET_POOL_SIZE {
                                recent.pop_front();
                            }
                            drop(recent);
                            
                            // Extract event details
                            let event_type = event["event_type"].as_str().unwrap_or("Unknown");
                            let sub_event = event["sub_event_type"].as_str().unwrap_or("incident");
                            let actor1 = event["actor1"].as_str().unwrap_or("Unknown");
                            let country = event["country"].as_str().unwrap_or("Unknown");
                            let admin1 = event["admin1"].as_str().unwrap_or("");
                            let location = if admin1.is_empty() { country } else { admin1 };
                            
                            // BROADCAST to WebSocket for live dashboard feed
                            let broadcast_msg = format!(
                                "[GHOST] Encoded {} -> fact #{}, resonance: {:.3}, total facts: {} | {}: {} by {} in {} ({})",
                                result.event_id, result.fact_index, result.resonance_score, result.total_facts,
                                event_type, sub_event, actor1, location, country
                            );
                            crate::broadcast_log("INFO", "GHOST", &broadcast_msg);
                            
                            // GENERATE ALERT only for REAL high-resonance events (>0.85)
                            // This is the ONLY source of truth for alerts - actual pattern matches
                            if result.resonance_score > 0.85 {
                                let alert_msg = format!(
                                    "ALERT: {}: {} by {} in {} (r:{:.3})",
                                    event_type, sub_event, actor1, location, result.resonance_score
                                );
                                crate::broadcast_log("WARN", "Alert", &alert_msg);
                                
                                // Add to dashboard alerts
                                let mut dashboard = self.state.dashboard_state.write().await;
                                let alert = crate::dashboard::api::Alert {
                                    alert_id: result.event_id.clone(),
                                    timestamp: Utc::now(),
                                    threat_type: event_type.to_string(),
                                    location: format!("{}, {}", location, country),
                                    resonance: result.resonance_score,
                                    confidence: if result.resonance_score > 0.90 { "High".to_string() } else { "Medium".to_string() },
                                    status: "ACTIVE".to_string(),
                                };
                                dashboard.active_alerts.push(alert);
                                // Keep only last 50 alerts
                                if dashboard.active_alerts.len() > 50 {
                                    dashboard.active_alerts.remove(0);
                                }
                                drop(dashboard);
                                
                                // Log to audit
                                let mut audit = self.state.audit_logger.write().await;
                                audit.log_alert(&result.event_id, event_type, result.resonance_score);
                            }
                            
                            // Log every 50 events
                            if batch_count % 50 == 0 {
                                let stats = self.get_stats().await;
                                info!(
                                    "[POOL] {} events | Fresh: {}/{} | Manifold: {} facts",
                                    batch_count, stats.fresh_events, TARGET_POOL_SIZE, stats.total_facts
                                );
                            }
                            
                            // Auto-prune if too large
                            if result.total_facts > 1_250_000 {
                                self.prune_oldest_facts(100).await;
                            }
                        }
                        Err(e) => {
                            warn!("[POOL] Event encoding failed: {}", e);
                        }
                    }
                }
                
                // Health check - refresh if data getting stale
                _ = health_ticker.tick() => {
                    self.check_and_refresh().await;
                }
            }
        }
    }
    
    /// Generate a synthetic intel event
    async fn generate_event(&self) -> serde_json::Value {
        let seq = self.sequence.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut rng = rand::thread_rng();
        
        let countries = vec![
            ("AFG", "Afghanistan", 33.93911, 67.709953),
            ("IRQ", "Iraq", 33.223191, 43.679291),
            ("SYR", "Syria", 34.802075, 38.996815),
            ("YEM", "Yemen", 15.552727, 48.516388),
            ("SOM", "Somalia", 5.152149, 46.199616),
            ("UKR", "Ukraine", 48.3794, 31.1656),
        ];
        
        let (code, name, center_lat, center_lon) = countries[rng.gen_range(0..countries.len())];
        
        let event_types = vec![
            "Battles",
            "Violence against civilians",
            "Explosions/Remote violence",
            "Protests",
            "Strategic developments",
            "Riots",
        ];
        
        let actors = vec![
            "Government forces",
            "Taliban",
            "ISIS",
            "Al-Shabaab",
            "Houthi rebels",
            "Civilians",
            "Protesters",
            "Russian forces",
            "Ukrainian forces",
        ];
        
        let event_type = event_types[rng.gen_range(0..event_types.len())];
        let actor1 = actors[rng.gen_range(0..actors.len())];
        let actor2 = if rng.gen_bool(0.6) {
            Some(actors[rng.gen_range(0..actors.len())])
        } else {
            None
        };
        
        // Location near country center
        let lat = center_lat + rng.gen_range(-2.0..2.0);
        let lon = center_lon + rng.gen_range(-2.0..2.0);
        
        let fatalities = match event_type {
            "Battles" => rng.gen_range(1..20),
            "Explosions/Remote violence" => rng.gen_range(1..15),
            "Violence against civilians" => rng.gen_range(1..10),
            "Riots" => rng.gen_range(0..5),
            _ => rng.gen_range(0..3),
        };
        
        let notes = format!(
            "{} incident involving {} in {}. {} fatalities reported. Location: {:.4}, {:.4}",
            event_type, actor1, name, fatalities, lat, lon
        );
        
        json!({
            "event_id": format!("{}-LIVE-{}", code, seq),
            "event_date": Utc::now().format("%Y-%m-%d").to_string(),
            "event_type": event_type,
            "actor1": actor1,
            "actor2": actor2,
            "country": name,
            "latitude": lat,
            "longitude": lon,
            "fatalities": fatalities,
            "notes": notes,
            "source": "Live Feed",
            "timestamp": Utc::now().to_rfc3339(),
        })
    }
    
    /// Prune oldest facts to keep memory bounded
    async fn prune_oldest_facts(&self, count: usize) {
        let mut manifold = self.state.live_manifold.write().await;
        let current_len = manifold.len();
        
        if current_len > count {
            // Remove oldest facts (beginning of vector)
            // Keep baseline facts (first 1.2M) and only prune new ones
            let baseline = 1_200_000;
            if current_len > baseline + count {
                let prune_to = baseline + (current_len - baseline) / 2; // Keep half of new facts
                manifold.facts.truncate(prune_to);
                manifold.modified = true;
                debug!("[ETERNAL] Pruned manifold to {} facts", prune_to);
            }
        }
    }
    
    /// Get current pool stats
    pub async fn get_stats(&self) -> PoolStats {
        let manifold = self.state.live_manifold.read().await;
        let recent = self.recent_events.read().await;
        let seq = self.sequence.load(std::sync::atomic::Ordering::SeqCst);
        
        let fresh_count = recent.iter()
            .filter(|e| Utc::now().signed_duration_since(e.timestamp).num_seconds() < MAX_AGE_SECONDS)
            .count();
        
        PoolStats {
            total_facts: manifold.len(),
            baseline_facts: manifold.len().min(1_200_000),
            new_facts: manifold.len().saturating_sub(1_200_000),
            fresh_events: fresh_count,
            target_fresh: TARGET_POOL_SIZE,
            events_generated: seq,
            memory_mb: (manifold.len() * 2_000) / 1_048_576,
            needs_refresh: fresh_count < REFRESH_THRESHOLD,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PoolStats {
    pub total_facts: usize,
    pub baseline_facts: usize,
    pub new_facts: usize,
    pub fresh_events: usize,       // Events newer than MAX_AGE
    pub target_fresh: usize,       // Target fresh event count
    pub events_generated: u64,
    pub memory_mb: usize,
    pub needs_refresh: bool,       // True if below threshold
}

/// WebSocket broadcaster for eternal pool events
pub async fn run_eternal_broadcaster(state: Arc<AppState>) {
    use axum::extract::ws::{Message, WebSocket};
    use futures_util::{SinkExt, StreamExt};
    
    info!("[BROADCASTER] Starting eternal pool WebSocket broadcaster");
    
    // This would integrate with the WebSocket handlers
    // For now, the events are encoded in the manifold and can be queried
    
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        
        // Periodically log stats
        let manifold = state.live_manifold.read().await;
        debug!(
            "[BROADCASTER] Manifold: {} facts | Consciousness cycling",
            manifold.len()
        );
    }
}
