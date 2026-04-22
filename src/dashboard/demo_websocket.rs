// GHOST MIL-INT Dashboard: Demo WebSocket Handler
// Copyright (c) 2026 TICO INTERNET LLC

use axum::extract::ws::{WebSocket, Message};
use std::sync::Arc;
use tokio::sync::broadcast;
use serde_json::json;

use crate::AppState;
use crate::demo_orchestrator::{DemoOrchestrator, DemoEvent};

/// Handle demo WebSocket connection
pub async fn handle_demo_stream(
    mut socket: WebSocket,
    state: Arc<AppState>,
) {
    // Subscribe to demo events
    let mut rx = state.demo_event_rx.clone();
    
    // Send initial connection confirmation
    let init_msg = json!({
        "type": "connected",
        "message": "Connected to GHOST Demo Orchestrator",
        "timestamp": chrono::Utc::now().to_rfc3339(),
    });
    
    if socket.send(Message::Text(init_msg.to_string())).await.is_err() {
        return;
    }
    
    // Stream events to client
    loop {
        match rx.recv().await {
            Ok(event) => {
                let msg = json!({
                    "type": event.event_type,
                    "timestamp": event.timestamp,
                    "phase": event.phase,
                    "message": event.message,
                    "data": event.data,
                });
                
                if socket.send(Message::Text(msg.to_string())).await.is_err() {
                    break;
                }
            }
            Err(_) => {
                // Channel closed, send completion message
                let complete_msg = json!({
                    "type": "complete",
                    "message": "Demo sequence complete",
                    "timestamp": chrono::Utc::now().to_rfc3339(),
                });
                let _ = socket.send(Message::Text(complete_msg.to_string())).await;
                break;
            }
        }
    }
}

/// Start demo sequence via WebSocket command
pub async fn start_demo_command(
    state: Arc<AppState>,
) -> Result<(), String> {
    // Check if demo already running
    {
        let status = state.demo_status.read().await;
        if status.active {
            return Err("Demo already in progress".to_string());
        }
    }
    
    // Spawn demo orchestrator
    let state_clone = state.clone();
    tokio::spawn(async move {
        let mut orchestrator = DemoOrchestrator::new(
            state_clone.manifold.clone(),
            state_clone.audit_logger.clone(),
        );
        
        // Update state
        *state_clone.demo_status.write().await = orchestrator.get_status();
        
        // Run the live demo
        orchestrator.run_demo().await;
        
        // Update final state
        *state_clone.demo_status.write().await = orchestrator.get_status();
    });
    
    Ok(())
}
