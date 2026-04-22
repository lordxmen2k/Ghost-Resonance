// GHOST MIL-INT Dashboard: WebSocket Handlers
// Copyright (c) 2026 TICO INTERNET LLC

use axum::extract::ws::{WebSocket, Message};
use futures_util::{sink::SinkExt, stream::StreamExt};
use std::sync::Arc;
use tokio::time::{interval, Duration};
use serde_json::json;
use crate::AppState;

pub async fn handle_consciousness_stream(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, _receiver) = socket.split();
    
    let mut ticker = interval(Duration::from_secs(2));
    let mut cycle: u64 = 154_800;
    
    loop {
        ticker.tick().await;
        
        cycle += 1;
        
        let states = ["PERCEPTION", "DREAMING", "REFLECTION", "DEEP_DREAM", "CONSOLIDATION", "QUESTIONING"];
        let state_name = states[(cycle % 6) as usize];
        
        let message = match state_name {
            "PERCEPTION" => json!({
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "cycle": cycle,
                "state": state_name,
                "focus": "Sector 7 grid reference",
                "resonant_concepts": 23,
                "strongest": {"concept": "Convoy ambush", "resonance": 0.91},
            }),
            "DREAMING" => json!({
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "cycle": cycle,
                "state": state_name,
                "synthesis": "Recent logistics + Historical pattern",
                "dream": "Potential staging area for indirect fire",
                "confidence": 0.73,
                "stability": 0.68,
            }),
            "REFLECTION" => json!({
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "cycle": cycle,
                "state": state_name,
                "examining": format!("Dream from cycle {}", cycle - 2000),
                "connection": "Both involve elevated terrain observation",
                "meta_pattern": "High ground advantage in asymmetric ops",
            }),
            "DEEP_DREAM" => json!({
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "cycle": cycle,
                "state": state_name,
                "chaining": ["Staging area", "Indirect fire", "Counter-battery"],
                "synthesis": "Recommend counter-battery radar positioning",
                "alert_triggered": cycle % 10 == 0,
            }),
            "CONSOLIDATION" => json!({
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "cycle": cycle,
                "state": state_name,
                "weak_memories_decayed": 12,
                "strong_memories_reinforced": 45,
                "manifold_size": 1247893,
            }),
            "QUESTIONING" => json!({
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "cycle": cycle,
                "state": state_name,
                "knowledge_gaps": ["Recent militia movements", "Fuel depot locations"],
                "curiosity_targets": ["Sector 8", "Route BLUE"],
            }),
            _ => json!({"state": "UNKNOWN"}),
        };
        
        if sender.send(Message::Text(message.to_string())).await.is_err() {
            break;
        }
    }
}

pub async fn handle_alerts_stream(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, _receiver) = socket.split();
    
    let mut ticker = interval(Duration::from_secs(5));
    let mut alert_counter: u64 = 100;
    
    loop {
        ticker.tick().await;
        
        alert_counter += 1;
        
        let threat_types = ["IED/Ambush", "Complex Attack", "Supply Interdiction", "Civil Unrest"];
        let threat = threat_types[(alert_counter % 4) as usize];
        let resonance = 0.85 + (alert_counter % 10) as f64 / 100.0;
        
        let message = json!({
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "alert_id": format!("A-{}", alert_counter),
            "threat_type": threat,
            "location": "Grid 42R PR 12345 67890",
            "resonance": resonance.min(0.95),
            "confidence": if resonance > 0.90 { "High" } else { "Medium" },
            "status": "ACTIVE",
            "indicators": [
                "Increased radio silence",
                "Vehicle staging detected"
            ],
        });
        
        if sender.send(Message::Text(message.to_string())).await.is_err() {
            break;
        }
    }
}
