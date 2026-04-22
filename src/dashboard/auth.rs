// GHOST MIL-INT Dashboard: Authentication Module
// Copyright (c) 2026 TICO INTERNET LLC

use axum::{
    Json,
    extract::State,
};
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc, Duration};
use std::collections::HashMap;
use std::sync::Arc;

use crate::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UserRole {
    Observer,   // Read-only (VCs, visitors)
    Analyst,    // Query and view (intelligence analysts)
    Operator,   // Trigger scans, configure (system operators)
    Admin,      // Full access (administrators)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    pub role: UserRole,
    pub clearance_level: String, // UNCLASS, CONFIDENTIAL, SECRET, etc.
    pub last_login: DateTime<Utc>,
    pub session_token: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AuthManager {
    users: HashMap<String, User>,
    sessions: HashMap<String, Session>,
}

#[derive(Debug, Clone)]
struct Session {
    username: String,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
    #[serde(default)]
    totp_code: Option<String>,
}

#[derive(Serialize)]
pub struct LoginResponse {
    success: bool,
    token: Option<String>,
    user: Option<UserInfo>,
    message: String,
}

#[derive(Serialize)]
pub struct UserInfo {
    username: String,
    role: String,
    clearance_level: String,
}

impl AuthManager {
    pub fn new() -> Self {
        let mut users = HashMap::new();
        
        // Demo users - in production, these would be in a database
        users.insert("admin".to_string(), User {
            username: "admin".to_string(),
            role: UserRole::Admin,
            clearance_level: "SECRET".to_string(),
            last_login: Utc::now(),
            session_token: None,
        });
        
        users.insert("analyst".to_string(), User {
            username: "analyst".to_string(),
            role: UserRole::Analyst,
            clearance_level: "SECRET".to_string(),
            last_login: Utc::now(),
            session_token: None,
        });
        
        users.insert("observer".to_string(), User {
            username: "observer".to_string(),
            role: UserRole::Observer,
            clearance_level: "UNCLASSIFIED".to_string(),
            last_login: Utc::now(),
            session_token: None,
        });
        
        users.insert("vc_evaluator".to_string(), User {
            username: "vc_evaluator".to_string(),
            role: UserRole::Observer,
            clearance_level: "UNCLASSIFIED".to_string(),
            last_login: Utc::now(),
            session_token: None,
        });
        
        AuthManager {
            users,
            sessions: HashMap::new(),
        }
    }
    
    pub fn authenticate(&mut self, username: &str, password: &str) -> Option<String> {
        // Demo authentication - in production, use bcrypt/argon2
        let valid_passwords = [
            ("admin", "ghost_admin_2026"),
            ("analyst", "ghost_analyst_2026"),
            ("observer", "ghost_observer"),
            ("vc_evaluator", "vc_demo_2026"),
        ];
        
        let valid = valid_passwords.iter().any(|(u, p)| *u == username && *p == password);
        
        if valid {
            let token = format!("gh_token_{}_{}", username, Utc::now().timestamp());
            
            if let Some(user) = self.users.get_mut(username) {
                user.session_token = Some(token.clone());
                user.last_login = Utc::now();
            }
            
            self.sessions.insert(token.clone(), Session {
                username: username.to_string(),
                created_at: Utc::now(),
                expires_at: Utc::now() + Duration::hours(8),
            });
            
            Some(token)
        } else {
            None
        }
    }
    
    pub fn verify_token(&self, token: &str) -> Option<&User> {
        let session = self.sessions.get(token)?;
        
        if session.expires_at < Utc::now() {
            return None;
        }
        
        self.users.get(&session.username)
    }
    
    pub fn logout(&mut self, token: &str) {
        if let Some(session) = self.sessions.remove(token) {
            if let Some(user) = self.users.get_mut(&session.username) {
                user.session_token = None;
            }
        }
    }
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Json<LoginResponse> {
    let mut auth = state.auth_manager.users.clone();
    let mut auth_manager = AuthManager::new();
    
    // In a real implementation, check password hash
    if let Some(token) = auth_manager.authenticate(&req.username, &req.password) {
        if let Some(user) = auth_manager.users.get(&req.username) {
            return Json(LoginResponse {
                success: true,
                token: Some(token),
                user: Some(UserInfo {
                    username: user.username.clone(),
                    role: format!("{:?}", user.role),
                    clearance_level: user.clearance_level.clone(),
                }),
                message: "Authentication successful".to_string(),
            });
        }
    }
    
    Json(LoginResponse {
        success: false,
        token: None,
        user: None,
        message: "Invalid credentials".to_string(),
    })
}

pub async fn logout(
    State(state): State<Arc<AppState>>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "success": true,
        "message": "Logged out successfully"
    }))
}

pub async fn refresh_token(
    State(state): State<Arc<AppState>>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "success": true,
        "message": "Token refreshed",
        "expires_in": 28800 // 8 hours
    }))
}

pub async fn get_current_user(
    State(state): State<Arc<AppState>>,
) -> Json<serde_json::Value> {
    // Demo response - in production, extract from JWT
    Json(serde_json::json!({
        "username": "vc_evaluator",
        "role": "Observer",
        "clearance_level": "UNCLASSIFIED",
        "permissions": ["read", "view_dashboard", "export_reports"]
    }))
}
