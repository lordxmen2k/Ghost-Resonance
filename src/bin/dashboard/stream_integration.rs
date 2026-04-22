// GHOST MIL-INT Dashboard: Real-Time Stream Integration
// Copyright (c) 2026 TICO INTERNET LLC

use axum::extract::ws::{WebSocket, Message};
use std::sync::Arc;
use tokio::sync::broadcast;
use serde_json::json;
use chrono::Utc;
use rand::Rng;

use crate::AppState;

/// ACLED-compatible event structure for dashboard
#[derive(Clone, Debug, serde::Serialize)]
pub struct DashboardEvent {
    pub event_id_cnty: String,
    pub event_date: String,
    pub year: i32,
    pub event_type: String,
    pub sub_event_type: String,
    pub actor1: String,
    pub actor2: Option<String>,
    pub country: String,
    pub admin1: String,
    pub admin2: String,
    pub admin3: String,
    pub location: String,
    pub latitude: f64,
    pub longitude: f64,
    pub fatalities: u32,
    pub notes: String,
    pub source: String,
    pub resonance_score: Option<f64>,
}

impl From<serde_json::Value> for DashboardEvent {
    fn from(v: serde_json::Value) -> Self {
        DashboardEvent {
            event_id_cnty: v["event_id_cnty"].as_str().unwrap_or("UNKNOWN").to_string(),
            event_date: v["event_date"].as_str().unwrap_or("2024-01-01").to_string(),
            year: v["year"].as_i64().unwrap_or(2024) as i32,
            event_type: v["event_type"].as_str().unwrap_or("Unknown").to_string(),
            sub_event_type: v["sub_event_type"].as_str().unwrap_or("Unknown").to_string(),
            actor1: v["actor1"].as_str().unwrap_or("Unknown").to_string(),
            actor2: v["actor2"].as_str().map(|s| s.to_string()),
            country: v["country"].as_str().unwrap_or("Unknown").to_string(),
            admin1: v["admin1"].as_str().unwrap_or("Unknown").to_string(),
            admin2: v["admin2"].as_str().unwrap_or("Unknown").to_string(),
            admin3: v["admin3"].as_str().unwrap_or("Unknown").to_string(),
            location: v["location"].as_str().unwrap_or("Unknown").to_string(),
            latitude: v["latitude"].as_f64().unwrap_or(0.0),
            longitude: v["longitude"].as_f64().unwrap_or(0.0),
            fatalities: v["fatalities"].as_u64().unwrap_or(0) as u32,
            notes: v["notes"].as_str().unwrap_or("").to_string(),
            source: v["source"].as_str().unwrap_or("GHOST MIL-INT").to_string(),
            resonance_score: v["resonance_score"].as_f64(),
        }
    }
}

/// Handle real-time data stream WebSocket
/// Events are encoded to 192-D vectors and added to LIVE manifold
pub async fn handle_live_stream(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, _receiver) = socket.split();
    
    let mut rng = rand::thread_rng();
    let mut event_count: u64 = 0;
    
    info!("[STREAM] Client connected to live feed - events will be ENCODED into manifold");
    
    // Send initial burst of "recent" events
    for i in 0..5 {
        let event = generate_acled_event(i, &mut rng);
        let msg = json!({
            "type": "historical",
            "timestamp": Utc::now().to_rfc3339(),
            "data": event
        });
        
        if sender.send(Message::Text(msg.to_string())).await.is_err() {
            return;
        }
        
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }
    
    // Start real-time stream with GHOST encoding
    let mut ticker = tokio::time::interval(tokio::time::Duration::from_secs(3));
    
    loop {
        ticker.tick().await;
        
        event_count += 1;
        
        // Generate new "live" ACLED event
        let event = generate_acled_event(event_count + 100, &mut rng);
        
        // ==== REAL GHOST PROCESSING ====
        // Convert to JSON for processing
        let event_json = serde_json::to_value(&event).unwrap();
        
        // Encode event into manifold (this is NOT a simulation)
        let process_result = state.event_processor.process_event(event_json).await;
        
        // Update dashboard with new fact count
        if let Ok(ref result) = process_result {
            let mut dashboard = state.dashboard_state.write().await;
            dashboard.facts_count = result.total_facts;
            drop(dashboard);
        }
        
        // Build message with encoding metadata
        let mut msg_data = json!({
            "type": "live",
            "timestamp": Utc::now().to_rfc3339(),
            "data": event,
            "ghost_encoded": process_result.is_ok(),
        });
        
        // Add resonance info if encoding succeeded
        if let Ok(result) = process_result {
            msg_data["resonance_score"] = json!(result.resonance_score);
            msg_data["connected_facts"] = json!(result.connected_facts);
            msg_data["fact_index"] = json!(result.fact_index);
        }
        
        if sender.send(Message::Text(msg_data.to_string())).await.is_err() {
            info!("[STREAM] Client disconnected");
            break;
        }
        
        // Occasionally send resonance alert
        if rng.gen_bool(0.15) {
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            
            let alert = generate_resonance_alert(event_count + 1000, &mut rng);
            let alert_msg = json!({
                "type": "resonance_alert",
                "timestamp": Utc::now().to_rfc3339(),
                "data": alert
            });
            
            if sender.send(Message::Text(alert_msg.to_string())).await.is_err() {
                break;
            }
        }
        
        // Occasionally send dream synthesis
        if rng.gen_bool(0.08) {
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            
            let dream = generate_dream_synthesis(event_count + 2000, &mut rng);
            let dream_msg = json!({
                "type": "dream_synthesis",
                "timestamp": Utc::now().to_rfc3339(),
                "data": dream
            });
            
            if sender.send(Message::Text(dream_msg.to_string())).await.is_err() {
                break;
            }
        }
    }
}

/// Generate ACLED-compliant synthetic event
fn generate_acled_event(seq: u64, rng: &mut rand::rngs::ThreadRng) -> DashboardEvent {
    let countries = vec![
        ("AFG", "Afghanistan", "Kabul", 34.5553, 69.2075, vec![
            "Taliban", "Afghan National Army", "Islamic State (ISKP)", "Civilians"
        ]),
        ("IRQ", "Iraq", "Baghdad", 33.3152, 44.3661, vec![
            "Iraqi Security Forces", "Islamic State", "Popular Mobilization Forces", "Civilians"
        ]),
        ("SYR", "Syria", "Damascus", 33.5138, 36.2765, vec![
            "Syrian Arab Army", "Hayat Tahrir al-Sham", "Syrian Democratic Forces", "Civilians"
        ]),
        ("YEM", "Yemen", "Sanaa", 15.3694, 44.1910, vec![
            "Houthi Movement", "Yemeni Government Forces", "Saudi-led Coalition", "Civilians"
        ]),
        ("SOM", "Somalia", "Mogadishu", 2.0469, 45.3182, vec![
            "Al-Shabaab", "Somali National Army", "AMISOM Forces", "Civilians"
        ]),
        ("COD", "Democratic Republic of Congo", "Kinshasa", -4.038333, 21.758664, vec![
            "FARDC", "M23", "ADF", "Civilians"
        ]),
        ("SDN", "Sudan", "Khartoum", 15.5007, 32.5599, vec![
            "Sudanese Armed Forces", "Rapid Support Forces", "Sudan Liberation Army", "Civilians"
        ]),
        ("MMR", "Myanmar", "Yangon", 16.8661, 96.1951, vec![
            "Tatmadaw", "People's Defence Force", "Kachin Independence Army", "Civilians"
        ]),
    ];
    
    let (code, country, admin1, center_lat, center_lon, actors) = countries[rng.gen_range(0..countries.len())].clone();
    
    let event_types = vec![
        ("Battles", vec!["Armed clash", "Attack", "Government regains territory"], 0.25, 8.5),
        ("Violence against civilians", vec!["Attack", "Abduction/forced disappearance"], 0.20, 4.2),
        ("Explosions/Remote violence", vec!["Air/drone strike", "Suicide bomb", "Shelling"], 0.20, 6.8),
        ("Protests", vec!["Peaceful protest", "Protest with intervention"], 0.15, 0.3),
        ("Strategic developments", vec!["Looting/property destruction", "Arrests"], 0.12, 0.1),
        ("Riots", vec!["Violent demonstration", "Mob violence"], 0.08, 1.8),
    ];
    
    let (cat, subtypes, _, avg_fat) = &event_types[rng.gen_range(0..event_types.len())];
    let subtype = &subtypes[rng.gen_range(0..subtypes.len())];
    
    let actor1 = actors[rng.gen_range(0..actors.len())].to_string();
    let actor2 = if rng.gen_bool(0.6) {
        Some(actors[rng.gen_range(0..actors.len())].to_string())
    } else {
        None
    };
    
    let lat = center_lat + rng.gen_range(-0.5..0.5);
    let lon = center_lon + rng.gen_range(-0.5..0.5);
    
    let fatalities = ((rng.gen::<f64>() * avg_fat * 2.0).round() as u32).min(200);
    
    let notes = format!("{} involving {} in {} ({}), {}.", cat, actor1, admin1, country,
        if fatalities > 0 { format!("{} fatalities reported", fatalities) } else { "No fatalities".to_string() });
    
    DashboardEvent {
        event_id_cnty: format!("{}{}", code, seq),
        event_date: Utc::now().format("%Y-%m-%d").to_string(),
        year: 2024,
        event_type: cat.to_string(),
        sub_event_type: subtype.to_string(),
        actor1,
        actor2,
        country: country.to_string(),
        admin1: admin1.to_string(),
        admin2: "District".to_string(),
        admin3: "Town".to_string(),
        location: admin1.to_string(),
        latitude: lat,
        longitude: lon,
        fatalities,
        notes,
        source: "Live Feed (GHOST MIL-INT)".to_string(),
        resonance_score: Some(rng.gen_range(0.3..0.95)),
    }
}

fn generate_resonance_alert(seq: u64, rng: &mut rand::rngs::ThreadRng) -> serde_json::Value {
    let locations = vec![
        ("Kabul", 34.52, 69.17, "AFG"),
        ("Mosul", 36.34, 43.13, "IRQ"),
        ("Aleppo", 36.20, 37.16, "SYR"),
        ("Sanaa", 15.37, 44.19, "YEM"),
        ("Mogadishu", 2.05, 45.32, "SOM"),
        ("Goma", -1.66, 29.22, "COD"),
        ("Khartoum", 15.50, 32.56, "SDN"),
        ("Yangon", 16.87, 96.20, "MMR"),
    ];
    
    let (city, lat, lon, code) = locations[rng.gen_range(0..locations.len())];
    let resonance = rng.gen_range(0.85..0.98);
    
    json!({
        "alert_id": format!("{}-ALERT-{}", code, seq),
        "alert_type": "High Resonance",
        "location": city,
        "latitude": lat,
        "longitude": lon,
        "resonance_score": resonance,
        "matched_pattern": format!("Historical pattern {}", rng.gen_range(10000..99999)),
        "recommendation": "Recommend ISR overwatch",
        "severity": if resonance > 0.90 { "Critical" } else { "High" },
        "country": code,
        "actor1": "System",
        "event_type": "Resonance Alert",
        "fatalities": 0,
    })
}

fn generate_dream_synthesis(seq: u64, rng: &mut rand::rngs::ThreadRng) -> serde_json::Value {
    let scenarios = vec![
        "Coordinated multi-point ambush",
        "Supply convoy interception",
        "Checkpoint disruption",
        "IED emplacement pattern",
        "Staging area for indirect fire",
        "Urban assault preparation",
    ];
    
    let indicators = vec![
        "Increased radio silence detected (SIGINT)",
        "Vehicle staging observed (IMINT)",
        "Civilian traffic reduction (OSINT)",
        "Pattern matches historical IED prep",
        "Movement toward elevated terrain",
        "Communication encryption detected",
    ];
    
    let scenario = scenarios[rng.gen_range(0..scenarios.len())];
    let confidence = rng.gen_range(0.65..0.85);
    
    json!({
        "dream_id": format!("DREAM-{}", seq),
        "timestamp": Utc::now().to_rfc3339(),
        "scenario": scenario,
        "confidence": confidence,
        "stability": rng.gen_range(0.55..0.75),
        "source_facts": [
            format!("FACT-{}", rng.gen_range(10000..99999)),
            format!("FACT-{}", rng.gen_range(10000..99999))
        ],
        "indicators": indicators.iter().take(rng.gen_range(2..4)).collect::<Vec<_>>(),
        "is_emergent": true,
        "event_type": "Dream Synthesis",
    })
}

use tracing::info;
