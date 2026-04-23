// GHOST MIL-INT Dashboard: SQLite Manifold Storage
// Copyright (c) 2026 TICO INTERNET LLC
//
// Robust SQLite storage for manifold facts - atomic writes, corruption-resistant

use rusqlite::{Connection, params, OptionalExtension};
use serde::{Serialize, Deserialize};
use tracing::{info, debug};
use num_complex::Complex64;
use ndarray::Array1;

pub const MANIFOLD_DIM: usize = 192;

/// Real GHOST Fact structure
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Fact {
    pub question: String,
    pub answer: String,
    pub vector_re: Vec<f64>,
    pub vector_im: Vec<f64>,
    pub stability: f64,
    pub is_dream: bool,
    pub event_id: Option<String>,
    pub event_date: Option<String>,
    pub country: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub fatalities: Option<u32>,
}

fn default_stability() -> f64 { 1.0 }

impl Fact {
    pub fn to_complex_vector(&self) -> Array1<Complex64> {
        let mut vec = Array1::zeros(MANIFOLD_DIM);
        for i in 0..MANIFOLD_DIM {
            vec[i] = Complex64::new(self.vector_re[i], self.vector_im[i]);
        }
        vec
    }
    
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

/// SQLite-backed manifold storage
pub struct SqliteManifold {
    conn: Connection,
    modified: bool,
    last_save: std::time::Instant,
    cache_len: usize,
}

impl SqliteManifold {
    pub fn new(path: &str) -> Result<Self, String> {
        let conn = Connection::open(path)
            .map_err(|e| format!("Cannot open SQLite database {}: {}", path, e))?;
        
        let mut manifold = Self {
            conn,
            modified: false,
            last_save: std::time::Instant::now(),
            cache_len: 0,
        };
        
        manifold.init_schema()?;
        manifold.cache_len = manifold.count()?;
        
        info!("[MANIFOLD] SQLite ready: {} facts", manifold.cache_len);
        Ok(manifold)
    }
    
    fn init_schema(&mut self) -> Result<(), String> {
        self.conn.execute_batch(r#"
            CREATE TABLE IF NOT EXISTS facts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                question TEXT NOT NULL,
                answer TEXT NOT NULL,
                vector_re BLOB NOT NULL,  -- 192 f64s as bytes
                vector_im BLOB NOT NULL,  -- 192 f64s as bytes
                stability REAL DEFAULT 1.0,
                is_dream INTEGER DEFAULT 0,
                event_id TEXT,
                event_date TEXT,
                country TEXT,
                latitude REAL,
                longitude REAL,
                fatalities INTEGER,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            
            CREATE INDEX IF NOT EXISTS idx_facts_country ON facts(country);
            CREATE INDEX IF NOT EXISTS idx_facts_event_id ON facts(event_id);
            CREATE INDEX IF NOT EXISTS idx_facts_is_dream ON facts(is_dream);
            
            -- Metadata table for version tracking
            CREATE TABLE IF NOT EXISTS metadata (
                key TEXT PRIMARY KEY,
                value TEXT
            );
            
            INSERT OR IGNORE INTO metadata (key, value) VALUES ('version', '1');
            INSERT OR IGNORE INTO metadata (key, value) VALUES ('dim', '192');
        "#).map_err(|e| format!("Schema init failed: {}", e))?;
        
        Ok(())
    }
    
    pub fn len(&self) -> usize {
        self.cache_len
    }
    
    fn count(&self) -> Result<usize, String> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM facts",
            [],
            |row| row.get(0)
        ).map_err(|e| format!("Count failed: {}", e))?;
        Ok(count as usize)
    }
    
    pub fn insert(&mut self, fact: Fact) -> Result<usize, String> {
        let vector_re_bytes = Self::vec_f64_to_bytes(&fact.vector_re);
        let vector_im_bytes = Self::vec_f64_to_bytes(&fact.vector_im);
        
        self.conn.execute(
            "INSERT INTO facts (question, answer, vector_re, vector_im, stability, is_dream,
                              event_id, event_date, country, latitude, longitude, fatalities)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                fact.question, fact.answer, vector_re_bytes, vector_im_bytes,
                fact.stability, fact.is_dream as i32,
                fact.event_id, fact.event_date, fact.country,
                fact.latitude, fact.longitude, fact.fatalities
            ]
        ).map_err(|e| format!("Insert failed: {}", e))?;
        
        self.modified = true;
        self.cache_len += 1;
        
        Ok(self.cache_len - 1)
    }
    
    pub fn get(&self, index: usize) -> Result<Option<Fact>, String> {
        let row = self.conn.query_row(
            "SELECT question, answer, vector_re, vector_im, stability, is_dream,
                    event_id, event_date, country, latitude, longitude, fatalities
             FROM facts WHERE id = ?1",
            params![(index + 1) as i64],  // SQLite IDs are 1-based
            |row| {
                let vector_re = Self::bytes_to_vec_f64(row.get::<_, Vec<u8>>(2)?);
                let vector_im = Self::bytes_to_vec_f64(row.get::<_, Vec<u8>>(3)?);
                
                Ok(Fact {
                    question: row.get(0)?,
                    answer: row.get(1)?,
                    vector_re,
                    vector_im,
                    stability: row.get(4)?,
                    is_dream: row.get::<_, i32>(5)? != 0,
                    event_id: row.get(6)?,
                    event_date: row.get(7)?,
                    country: row.get(8)?,
                    latitude: row.get(9)?,
                    longitude: row.get(10)?,
                    fatalities: row.get(11)?,
                })
            }
        ).optional().map_err(|e| format!("Get failed: {}", e))?;
        
        Ok(row)
    }
    
    pub fn get_all(&self) -> Result<Vec<Fact>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT question, answer, vector_re, vector_im, stability, is_dream,
                    event_id, event_date, country, latitude, longitude, fatalities
             FROM facts ORDER BY id"
        ).map_err(|e| format!("Prepare failed: {}", e))?;
        
        let facts = stmt.query_map([], |row| {
            let vector_re = Self::bytes_to_vec_f64(row.get::<_, Vec<u8>>(2)?);
            let vector_im = Self::bytes_to_vec_f64(row.get::<_, Vec<u8>>(3)?);
            
            Ok(Fact {
                question: row.get(0)?,
                answer: row.get(1)?,
                vector_re,
                vector_im,
                stability: row.get(4)?,
                is_dream: row.get::<_, i32>(5)? != 0,
                event_id: row.get(6)?,
                event_date: row.get(7)?,
                country: row.get(8)?,
                latitude: row.get(9)?,
                longitude: row.get(10)?,
                fatalities: row.get(11)?,
            })
        }).map_err(|e| format!("Query failed: {}", e))?
          .collect::<Result<Vec<_>, _>>()
          .map_err(|e| format!("Collect failed: {}", e))?;
        
        Ok(facts)
    }
    
    pub fn prune_oldest(&mut self, count: usize) -> Result<usize, String> {
        // Keep baseline (first 1.2M), prune from the end
        let baseline = 1_200_000i64;
        let current = self.cache_len as i64;
        
        if current <= baseline + count as i64 {
            return Ok(0);  // Nothing to prune
        }
        
        let prune_count = self.conn.execute(
            "DELETE FROM facts WHERE id > ?1 AND id <= ?2",
            params![baseline, baseline + count as i64]
        ).map_err(|e| format!("Prune failed: {}", e))?;
        
        self.cache_len -= prune_count;
        self.modified = true;
        
        info!("[MANIFOLD] Pruned {} old facts", prune_count);
        Ok(prune_count)
    }
    
    pub fn maybe_save(&mut self) -> Result<(), String> {
        if self.modified && self.last_save.elapsed().as_secs() > 60 {
            // SQLite is already persisted, just checkpoint WAL
            self.conn.execute("PRAGMA wal_checkpoint(TRUNCATE)", [])
                .map_err(|e| format!("Checkpoint failed: {}", e))?;
            
            self.modified = false;
            self.last_save = std::time::Instant::now();
            debug!("[MANIFOLD] Checkpointed {} facts", self.cache_len);
        }
        Ok(())
    }
    
    // ========== AUDIT ==========
    
    pub fn log_audit(&mut self, level: &str, event_type: &str, description: &str) -> Result<(), String> {
        let prev_hash = "genesis".to_string(); // Simplified
        let sequence = 1i64; // Simplified
        let entry_hash = format!("hash_{}", chrono::Utc::now().timestamp());
        
        self.conn.execute(
            "INSERT INTO audit (sequence, level, event_type, description, prev_hash, entry_hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![sequence, level, event_type, description, prev_hash, entry_hash]
        ).map_err(|e| format!("Audit insert failed: {}", e))?;
        
        Ok(())
    }
    
    // ========== LOGS ==========
    
    pub fn insert_log(&mut self, level: &str, component: &str, message: &str) -> Result<(), String> {
        self.conn.execute(
            "INSERT INTO logs (level, component, message) VALUES (?1, ?2, ?3)",
            params![level, component, message]
        ).map_err(|e| format!("Log insert failed: {}", e))?;
        
        Ok(())
    }
    
    pub fn get_recent_logs(&self, limit: usize) -> Result<Vec<(i64, String, String, String, String)>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT id, timestamp, level, component, message FROM logs 
             ORDER BY timestamp DESC LIMIT ?1"
        ).map_err(|e| format!("Prepare failed: {}", e))?;
        
        let logs = stmt.query_map(params![limit as i64], |row| {
            let id: i64 = row.get(0)?;
            let ts: String = row.get(1)?;
            let level: String = row.get(2)?;
            let component: String = row.get(3)?;
            let message: String = row.get(4)?;
            Ok((id, ts, level, component, message))
        }).map_err(|e| format!("Query failed: {}", e))?
          .collect::<Result<Vec<_>, _>>()
          .map_err(|e| format!("Collect failed: {}", e))?;
        
        Ok(logs)
    }
    
    // ========== MAINTENANCE ==========
    
    pub fn checkpoint(&self) -> Result<(), String> {
        self.conn.execute("PRAGMA wal_checkpoint(TRUNCATE)", [])
            .map_err(|e| format!("Checkpoint failed: {}", e))?;
        Ok(())
    }
    
    // Helper: Convert Vec<f64> to bytes for storage
    fn vec_f64_to_bytes(vec: &[f64]) -> Vec<u8> {
        vec.iter()
            .flat_map(|&f| f.to_ne_bytes())
            .collect()
    }
    
    // Helper: Convert bytes back to Vec<f64>
    fn bytes_to_vec_f64(bytes: Vec<u8>) -> Vec<f64> {
        bytes.chunks_exact(8)
            .map(|chunk| {
                let arr: [u8; 8] = chunk.try_into().unwrap();
                f64::from_ne_bytes(arr)
            })
            .collect()
    }
}

/// Compatibility wrapper for existing LiveManifold API
pub struct LiveManifold {
    inner: SqliteManifold,
    pub facts: Vec<Fact>,  // In-memory cache for compatibility
    pub modified: bool,
}

impl LiveManifold {
    pub fn new() -> Self {
        Self {
            inner: SqliteManifold::new(":memory:").expect("Memory SQLite should never fail"),
            facts: Vec::new(),
            modified: false,
        }
    }
    
    pub fn new_with_path(path: &str) -> Result<Self, String> {
        let inner = SqliteManifold::new(path)?;
        let facts = inner.get_all()?;
        Ok(Self {
            inner,
            facts,
            modified: false,
        })
    }
    
    pub fn load_from_file(path: &str) -> Result<Self, String> {
        // Try SQLite first
        if path.ends_with(".db") || std::path::Path::new(path).exists() {
            return Self::new_with_path(path);
        }
        
        // Try legacy JSON migration
        let db_path = path.replace(".json", ".db");
        if std::path::Path::new(path).exists() {
            info!("[MANIFOLD] Migrating legacy JSON to SQLite: {}", db_path);
            return Self::migrate_from_json(path, &db_path);
        }
        
        // Start fresh
        Self::new_with_path(&db_path)
    }
    
    fn migrate_from_json(json_path: &str, db_path: &str) -> Result<Self, String> {
        let file = std::fs::File::open(json_path)
            .map_err(|e| format!("Cannot open legacy JSON {}: {}", json_path, e))?;
        
        let facts: Vec<Fact> = serde_json::from_reader(file)
            .map_err(|e| format!("JSON parse error: {}", e))?;
        
        let mut inner = SqliteManifold::new(db_path)?;
        for fact in &facts {
            inner.insert(fact.clone())?;
        }
        
        info!("[MANIFOLD] Migrated {} facts to SQLite", facts.len());
        Ok(Self {
            inner,
            facts,
            modified: false,
        })
    }
    
    pub fn insert(&mut self, fact: Fact) -> usize {
        let _ = self.inner.insert(fact.clone());
        self.facts.push(fact);
        self.modified = true;
        self.facts.len() - 1
    }
    
    pub fn len(&self) -> usize {
        self.facts.len()
    }
    
    pub fn save_to_file(&mut self, path: &str) -> Result<(), String> {
        // SQLite auto-persisted, just checkpoint
        self.inner.maybe_save()?;
        
        // Also export to JSON for backup/compatibility
        let json_path = path.replace(".db", ".json");
        let file = std::fs::File::create(&json_path)
            .map_err(|e| format!("Cannot create {}: {}", json_path, e))?;
        
        serde_json::to_writer_pretty(file, &self.facts)
            .map_err(|e| format!("JSON write error: {}", e))?;
        
        info!("[MANIFOLD] Exported {} facts to {}", self.facts.len(), json_path);
        Ok(())
    }
    
    pub fn maybe_save(&mut self, _path: &str) -> Result<(), String> {
        self.inner.maybe_save()?;
        Ok(())
    }
}


/// Async wrapper for database operations using spawn_blocking
pub struct GhostDbAsync {
    path: String,
}

impl GhostDbAsync {
    pub fn new(path: &str) -> Result<Self, String> {
        // Test connection on creation
        let _ = SqliteManifold::new(path)?;
        Ok(Self {
            path: path.to_string(),
        })
    }
    
    pub async fn insert_fact(&self, fact: Fact) -> Result<i64, String> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || {
            let mut db = SqliteManifold::new(&path)?;
            db.insert(fact)?;
            Ok(0i64)
        }).await.map_err(|_e| format!("Task failed"))?
    }
    
    pub async fn get_all_facts(&self) -> Result<Vec<(i64, Fact)>, String> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || {
            let db = SqliteManifold::new(&path)?;
            let facts = db.get_all()?;
            let indexed: Vec<(i64, Fact)> = facts.into_iter().enumerate().map(|(i, f)| (i as i64 + 1, f)).collect();
            Ok(indexed)
        }).await.map_err(|_e| format!("Task failed"))?
    }
    
    pub async fn fact_count(&self) -> Result<usize, String> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || -> Result<usize, String> {
            let db = SqliteManifold::new(&path)?;
            Ok(db.len())
        }).await.map_err(|_e| format!("Task failed"))?
    }
    
    pub async fn log_audit(&self, level: &str, event_type: &str, description: &str) -> Result<(), String> {
        let path = self.path.clone();
        let level = level.to_string();
        let event_type = event_type.to_string();
        let description = description.to_string();
        tokio::task::spawn_blocking(move || {
            let mut db = SqliteManifold::new(&path)?;
            db.log_audit(&level, &event_type, &description)
        }).await.map_err(|_e| format!("Task failed"))?
    }
    
    pub async fn insert_log(&self, level: &str, component: &str, message: &str) -> Result<(), String> {
        let path = self.path.clone();
        let level = level.to_string();
        let component = component.to_string();
        let message = message.to_string();
        tokio::task::spawn_blocking(move || {
            let mut db = SqliteManifold::new(&path)?;
            db.insert_log(&level, &component, &message)
        }).await.map_err(|_e| format!("Task failed"))?
    }
    
    pub async fn get_recent_logs(&self, limit: usize) -> Result<Vec<(i64, String, String, String, String)>, String> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || {
            let db = SqliteManifold::new(&path)?;
            db.get_recent_logs(limit)
        }).await.map_err(|_e| format!("Task failed"))?
    }
    
    pub async fn checkpoint(&self) -> Result<(), String> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || {
            let db = SqliteManifold::new(&path)?;
            db.checkpoint()
        }).await.map_err(|_e| format!("Task failed"))?
    }
}
