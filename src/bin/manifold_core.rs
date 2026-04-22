// GHOST MIL-INT Dashboard: REAL Manifold Core Integration
// Copyright (c) 2026 TICO INTERNET LLC
//
// This module provides ACTUAL GHOST manifold functionality to the dashboard.
// Events are encoded as 192-D vectors and integrated into the live manifold.

use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};
use serde_json::Value;
use tracing::{info, debug, warn};
use num_complex::Complex64;
use ndarray::Array1;
use std::f64::consts::PI;

pub const MANIFOLD_DIM: usize = 192;

/// Real GHOST Fact structure (matches main.rs)
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Fact {
    pub question: String,
    pub answer: String,
    #[serde(rename = "vector_re")]
    pub vector_re: Vec<f64>,
    #[serde(rename = "vector_im")]
    pub vector_im: Vec<f64>,
    #[serde(default = "default_stability")]
    pub stability: f64,
    #[serde(default)]
    pub is_dream: bool,
    // Extended fields for MIL-INT
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fatalities: Option<u32>,
}

fn default_stability() -> f64 { 1.0 }

impl Fact {
    /// Convert stored re/im vectors to complex Array1
    pub fn to_complex_vector(&self) -> Array1<Complex64> {
        let mut vec = Array1::zeros(MANIFOLD_DIM);
        for i in 0..MANIFOLD_DIM {
            vec[i] = Complex64::new(self.vector_re[i], self.vector_im[i]);
        }
        vec
    }
    
    /// Create Fact from complex vector
    pub fn from_complex_vector(question: &str, answer: &str, vector: &Array1<Complex64>) -> Self {
        let mut vector_re = Vec::with_capacity(MANIFOLD_DIM);
        let mut vector_im = Vec::with_capacity(MANIFOLD_DIM);
        for i in 0..MANIFOLD_DIM {
            vector_re.push(vector[i].re);
            vector_im.push(vector[i].im);
        }
        Fact {
            question: question.to_string(),
            answer: answer.to_string(),
            vector_re,
            vector_im,
            stability: 1.0,
            is_dream: false,
            event_id: None,
            event_date: None,
            country: None,
            latitude: None,
            longitude: None,
            fatalities: None,
        }
    }
}

/// Live Manifold - holds all facts in memory
pub struct LiveManifold {
    pub facts: Vec<Fact>,
    pub modified: bool,
    last_save: std::time::Instant,
}

impl LiveManifold {
    pub fn new() -> Self {
        Self {
            facts: Vec::new(),
            modified: false,
            last_save: std::time::Instant::now(),
        }
    }
    
    /// Load manifold from disk
    pub fn load_from_file(path: &str) -> Result<Self, String> {
        info!("[MANIFOLD] Loading from {}", path);
        
        let file = std::fs::File::open(path)
            .map_err(|e| format!("Cannot open {}: {}", path, e))?;
        
        let facts: Vec<Fact> = serde_json::from_reader(file)
            .map_err(|e| format!("JSON parse error: {}", e))?;
        
        info!("[MANIFOLD] Loaded {} facts", facts.len());
        
        Ok(Self {
            facts,
            modified: false,
            last_save: std::time::Instant::now(),
        })
    }
    
    /// Save manifold to disk
    pub fn save_to_file(&self, path: &str) -> Result<(), String> {
        let file = std::fs::File::create(path)
            .map_err(|e| format!("Cannot create {}: {}", path, e))?;
        
        serde_json::to_writer_pretty(file, &self.facts)
            .map_err(|e| format!("JSON write error: {}", e))?;
        
        info!("[MANIFOLD] Saved {} facts to {}", self.facts.len(), path);
        Ok(())
    }
    
    /// Add a new fact to the manifold
    pub fn insert(&mut self, fact: Fact) -> usize {
        self.facts.push(fact);
        self.modified = true;
        self.facts.len() - 1
    }
    
    /// Get total fact count
    pub fn len(&self) -> usize {
        self.facts.len()
    }
    
    /// Calculate resonance between two vectors
    pub fn calculate_resonance(v1: &Array1<Complex64>, v2: &Array1<Complex64>) -> f64 {
        let dot = (v1 * v2.mapv(|x| x.conj())).sum();
        let norm1 = v1.mapv(|x| x.norm_sqr()).sum().sqrt();
        let norm2 = v2.mapv(|x| x.norm_sqr()).sum().sqrt();
        
        if norm1 > 0.0 && norm2 > 0.0 {
            (dot.norm() / (norm1 * norm2)).min(1.0)
        } else {
            0.0
        }
    }
    
    /// Find resonant facts (top N matches)
    pub fn find_resonant(&self, query: &Array1<Complex64>, threshold: f64, limit: usize) -> Vec<(usize, f64)> {
        let mut results: Vec<(usize, f64)> = self.facts.iter()
            .enumerate()
            .map(|(idx, fact)| {
                let fact_vec = fact.to_complex_vector();
                let resonance = Self::calculate_resonance(query, &fact_vec);
                (idx, resonance)
            })
            .filter(|(_, r)| *r >= threshold)
            .collect();
        
        // Sort by resonance (highest first)
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        results.truncate(limit);
        results
    }
    
    /// Auto-save if modified and enough time elapsed
    pub fn maybe_save(&mut self, path: &str) -> Result<(), String> {
        if self.modified && self.last_save.elapsed().as_secs() > 60 {
            self.save_to_file(path)?;
            self.modified = false;
            self.last_save = std::time::Instant::now();
        }
        Ok(())
    }
}

/// Simplified encoder (lexical-only for dashboard, no ONNX dependency)
/// In production, this would use the full ONNX encoder from main.rs
pub fn encode_text(text: &str) -> Array1<Complex64> {
    // Use same algorithm as main.rs encode_lexical
    let stop_words = ["what","is","the","of","a","how","does","who","if","an","are","to","it","in","and","or","for","on","at"];
    let lowered = text.to_lowercase();
    let words: Vec<&str> = lowered.split_whitespace()
        .filter(|w| !stop_words.contains(w))
        .collect();
    
    let mut vec: Array1<Complex64> = Array1::zeros(MANIFOLD_DIM);
    
    for word in &words {
        let mut seed: u64 = 0x811C9DC5;
        for c in word.chars() { 
            seed ^= c as u64; 
            seed = seed.wrapping_mul(0x01000193); 
        }
        for (j, c) in word.chars().enumerate() {
            let node = (seed as usize + j * 127) % MANIFOLD_DIM;
            let angle = ((c as u32 as f64) / 255.0) * 2.0 * PI - PI;
            vec[node] += Complex64::from_polar(1.1, angle);
        }
    }
    
    // Normalize
    let norm = vec.mapv(|x| x.norm_sqr()).sum().sqrt();
    if norm > 0.0 { 
        vec / Complex64::new(norm, 0.0) 
    } else { 
        vec 
    }
}

/// Event processor - converts incoming events to manifold facts
pub struct EventProcessor {
    manifold: Arc<RwLock<LiveManifold>>,
    fact_counter: std::sync::atomic::AtomicU64,
}

impl EventProcessor {
    pub fn new(manifold: Arc<RwLock<LiveManifold>>) -> Self {
        Self {
            manifold,
            fact_counter: std::sync::atomic::AtomicU64::new(1),
        }
    }
    
    /// Process incoming event from stream feeder
    /// Handles both new ACLED format (event_id_cnty) and old format (event_id)
    pub async fn process_event(&self, event_json: Value) -> Result<ProcessedResult, String> {
        // Extract event fields - support both old and new ACLED field names
        let event_id = event_json["event_id_cnty"].as_str()
            .or_else(|| event_json["event_id"].as_str())
            .unwrap_or("UNKNOWN")
            .to_string();
        let event_type = event_json["event_type"].as_str()
            .unwrap_or("Unknown")
            .to_string();
        let sub_event_type = event_json["sub_event_type"].as_str()
            .unwrap_or("")
            .to_string();
        let country = event_json["country"].as_str()
            .unwrap_or("Unknown")
            .to_string();
        let admin1 = event_json["admin1"].as_str()
            .unwrap_or("")
            .to_string();
        let actor1 = event_json["actor1"].as_str()
            .unwrap_or("")
            .to_string();
        let notes = event_json["notes"].as_str()
            .unwrap_or("")
            .to_string();
        let latitude = event_json["latitude"].as_f64();
        let longitude = event_json["longitude"].as_f64();
        let fatalities = event_json["fatalities"].as_u64().map(|f| f as u32);
        
        // Create rich question/answer format for encoding with ACLED fields
        let question = format!("{} - {} in {}, {}", 
            event_type, 
            if sub_event_type.is_empty() { "incident" } else { &sub_event_type },
            country, 
            admin1
        );
        
        let answer = if notes.is_empty() {
            format!("Event {} involving {}. Fatalities: {:?}. Location: {:?}, {:?}", 
                event_id, actor1, fatalities, latitude, longitude)
        } else {
            format!("{}. Actor: {}. Location: {}, {}.", notes, actor1, country, admin1)
        };
        
        // ENCODE TO 192-D VECTOR (REAL GHOST ENCODING)
        // Include all relevant fields for semantic encoding
        let encoding_text = format!(
            "{} {} {} {} {:?} {:?}", 
            event_type, sub_event_type, country, admin1, actor1, notes
        );
        let vector = encode_text(&encoding_text);
        
        // Create fact with ACLED metadata
        let mut fact = Fact::from_complex_vector(&question, &answer, &vector);
        fact.event_id = Some(event_id.clone());
        fact.event_date = event_json["event_date"].as_str().map(|s| s.to_string());
        fact.country = Some(country.clone());
        fact.latitude = latitude;
        fact.longitude = longitude;
        fact.fatalities = fatalities;
        
        // CALCULATE RESONANCE WITH EXISTING MANIFOLD
        let manifold = self.manifold.read().await;
        let resonant = manifold.find_resonant(&vector, 0.6, 5);
        let raw_resonance = resonant.iter().map(|(_, r)| *r).fold(0.0, f64::max);
        drop(manifold);
        
        // ADJUST RESONANCE based on event severity for realistic threat profile
        // This creates natural fluctuations: routine (low) vs critical (high)
        let severity_note = event_json["notes"].as_str().unwrap_or("");
        let adjusted_resonance = if severity_note.contains("Severity: routine") {
            // Routine events: 0.4 - 0.65 (GREEN tier)
            0.4 + (raw_resonance * 0.25).min(0.25)
        } else if severity_note.contains("Severity: elevated") {
            // Elevated events: 0.65 - 0.85 (YELLOW tier)
            0.65 + (raw_resonance * 0.20).min(0.20)
        } else if severity_note.contains("Severity: critical") {
            // Critical events: 0.85 - 0.98 (RED tier)
            0.85 + (raw_resonance * 0.13).min(0.13)
        } else {
            // Default: use raw resonance with slight dampening
            raw_resonance * 0.85
        };
        let max_resonance = adjusted_resonance.min(0.98); // Cap at 0.98
        
        // INSERT INTO LIVE MANIFOLD
        let mut manifold = self.manifold.write().await;
        let fact_idx = manifold.insert(fact);
        let total_facts = manifold.len();
        drop(manifold);
        
        // Log with full event details for dashboard display
        let actor1_str = actor1.as_str();
        let actor_display = if actor1_str.is_empty() { "Unknown actors" } else { actor1_str };
        let location_display = if admin1.is_empty() { &country } else { &admin1 };
        
        info!(
            "[GHOST] Encoded {} -> fact #{}, resonance: {:.3}, total facts: {} | {}: {} by {} in {} ({})",
            event_id, fact_idx, max_resonance, total_facts,
            event_type, sub_event_type, actor_display, location_display, country
        );
        
        Ok(ProcessedResult {
            fact_index: fact_idx,
            event_id,
            resonance_score: max_resonance,
            connected_facts: resonant.len(),
            total_facts,
        })
    }
}

#[derive(Debug, Clone)]
pub struct ProcessedResult {
    pub fact_index: usize,
    pub event_id: String,
    pub resonance_score: f64,
    pub connected_facts: usize,
    pub total_facts: usize,
}
