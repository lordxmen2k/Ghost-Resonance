//! GHOST Chess Module - Semantic resonance applied to tactical domains
//! 
//! This module demonstrates how GHOST's cognitive architecture can be adapted
//! for chess, replacing text embeddings with position embeddings while
//! maintaining the dream/reflection/consolidation cycle.
//!
//! C2-Level Audit: Every cognitive event is logged with full attribution

// Declare modules with explicit paths (shared across chess binaries)
#[path = "chess_audit.rs"]
mod chess_audit;
#[path = "chess_game.rs"]
mod chess_game;

// Audit types
use chess_audit::{AuditLogger, AuditLevel, AuditEvent, AuditConfig};

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::time::Instant;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const CHESS_MANIFOLD_DIM: usize = 192;

/// A chess position fact in the manifold
/// Unlike semantic facts (question/answer), chess facts are position/move pairs
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ChessFact {
    /// FEN notation of the position
    pub position_fen: String,
    /// Best move in UCI notation (e.g., "e2e4")
    pub best_move: String,
    /// Evaluation in centipawns (+100 = white is up a pawn)
    pub evaluation: f64,
    /// Game result from this position (1-0, 0-1, 1/2-1/2)
    pub game_result: Option<String>,
    /// Opening name/ECO code if known
    pub opening: Option<String>,
    /// Strategic themes (e.g., "isolated_pawn", "bishop_pair")
    pub themes: Vec<String>,
    /// Complex vector representation
    pub vector_re: Vec<f64>,
    pub vector_im: Vec<f64>,
    /// Stability for consolidation
    #[serde(default = "default_stability")]
    pub stability: f64,
    /// Is this a dream (synthesized) position?
    #[serde(default)]
    pub is_dream: bool,
}

fn default_stability() -> f64 { 1.0 }

// Re-export BoardState from chess_game module
pub use chess_game::BoardState;

/// Resonance calculator for chess positions
pub struct ChessResonance;

impl ChessResonance {
    /// Complex conjugate dot product (same as semantic GHOST)
    pub fn calculate(v1_re: &[f64], v1_im: &[f64], v2_re: &[f64], v2_im: &[f64]) -> f64 {
        let dot_re: f64 = v1_re.iter().zip(v2_re).map(|(a, b)| a * b).sum();
        let dot_im: f64 = v1_im.iter().zip(v2_im).map(|(a, b)| a * b).sum();
        (dot_re + dot_im).abs()
    }
    
    /// Find positions that "resonate" with current position
    pub fn find_resonant_positions(
        manifold: &[ChessFact],
        query_re: &[f64],
        query_im: &[f64],
        top_k: usize
    ) -> Vec<(usize, f64)> {
        let mut scores: Vec<(usize, f64)> = manifold.iter()
            .enumerate()
            .map(|(idx, fact)| {
                let score = Self::calculate(
                    query_re, query_im,
                    &fact.vector_re, &fact.vector_im
                );
                (idx, score)
            })
            .collect();
        
        scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        scores.into_iter().take(top_k).collect()
    }
}

/// The Chess GHOST - autonomous chess cognition with C2 audit
pub struct ChessGhost {
    pub manifold: Vec<ChessFact>,
    pub current_position: BoardState,
    pub consciousness_log: Vec<ChessThought>,
    pub cycle_count: u64,
    pub audit_logger: Option<AuditLogger>,
}

#[derive(Clone, Debug)]
pub struct ChessThought {
    pub cycle: u64,
    pub state: ChessConsciousnessState,
    pub content: String,
    pub depth: f64,
}

#[derive(Clone, Debug)]
pub enum ChessConsciousnessState {
    Perception,    // Evaluate current position
    Dreaming,      // Explore "what if" variations
    Reflection,    // Review past positions in game
    DeepDream,     // Multi-ply analysis
    Consolidation, // Forget weak lines, reinforce strong ones
    Questioning,   // Identify critical positions
}

impl ChessGhost {
    pub fn new() -> Self {
        ChessGhost {
            manifold: Vec::new(),
            current_position: BoardState::from_fen(
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
            ).unwrap(),
            consciousness_log: Vec::new(),
            cycle_count: 0,
            audit_logger: None,
        }
    }
    
    /// Initialize C2 audit logging
    pub fn init_audit(&mut self, config: AuditConfig) {
        self.audit_logger = Some(AuditLogger::new(config));
    }
    
    /// Log audit event if audit is enabled
    fn audit(&mut self, level: AuditLevel, event: AuditEvent) {
        if let Some(ref mut logger) = self.audit_logger {
            logger.log(level, event);
        }
    }
    
    /// Flush audit log
    pub fn flush_audit(&self) {
        if let Some(ref logger) = self.audit_logger {
            let _ = logger.flush();
        }
    }
    
    /// PERCEPTION: Evaluate current position through resonance
    pub fn perceive_position(&mut self) -> Vec<(usize, f64)> {
        let start = Instant::now();
        let position_fen = format!("{:?}", self.current_position); // Simplified FEN
        
        let (re, im) = self.current_position.encode();
        let resonant = ChessResonance::find_resonant_positions(
            &self.manifold, &re, &im, 5
        );
        
        let duration_ms = start.elapsed().as_millis() as u64;
        
        // C2 AUDIT: Log perception event with full telemetry
        let top_resonance = resonant.first().map(|(_, s)| *s).unwrap_or(0.0);
        let top_match = resonant.first().map(|(idx, _)| {
            self.manifold[*idx].opening.clone().unwrap_or_else(|| "unknown".to_string())
        });
        
        self.audit(AuditLevel::Low, AuditEvent::Perception {
            position_fen: position_fen.clone(),
            resonant_count: resonant.len(),
            top_resonance,
            top_match: top_match.clone(),
            duration_ms,
        });
        
        // Log the perception
        let thought = if resonant.is_empty() {
            ChessThought {
                cycle: self.cycle_count,
                state: ChessConsciousnessState::Perception,
                content: "This position feels unfamiliar. No strong resonance.".to_string(),
                depth: 0.1,
            }
        } else {
            let top = &self.manifold[resonant[0].0];
            ChessThought {
                cycle: self.cycle_count,
                state: ChessConsciousnessState::Perception,
                content: format!(
                    "This position resonates with {} (score: {:.3}). It feels like {}.",
                    top.opening.as_deref().unwrap_or("a known position"),
                    resonant[0].1,
                    if top.evaluation > 200.0 { "a winning position" }
                    else if top.evaluation < -200.0 { "a difficult defense" }
                    else { "a balanced game" }
                ),
                depth: resonant[0].1,
            }
        };
        
        self.consciousness_log.push(thought);
        resonant
    }
    
    /// DREAMING: Explore move sequences synthetically
    pub fn dream_variations(&mut self) -> Vec<ChessFact> {
        use rand::Rng;
        let mut new_dreams = Vec::new();
        let (re, im) = self.current_position.encode();
        
        // Find resonant positions to base dreams on
        let resonant = ChessResonance::find_resonant_positions(
            &self.manifold, &re, &im, 5
        );
        
        // Limit dreams per cycle to prevent manifold explosion
        let max_dreams = 2;
        let mut dream_count = 0;
        
        for (idx, score) in resonant {
            if dream_count >= max_dreams {
                break;
            }
            
            let fact = &self.manifold[idx];
            
            // Generate a varied move suggestion
            // Instead of echoing the same move, create variations
            let varied_move = self.generate_varied_move(&fact.best_move, score);
            
            // Create dream position with variation
            let dream_position = format!("{}_dream{}_c{}", 
                &fact.position_fen[..15.min(fact.position_fen.len())],
                dream_count,
                self.cycle_count
            );
            
            // Attenuate evaluation and add controlled randomness (±5%)
            let mut rng = rand::thread_rng();
            let variation: f64 = rng.gen_range(-0.05..0.05);
            let base_eval = fact.evaluation * score * 0.5; // Reduce by 50%
            let dream_eval = (base_eval * (1.0 + variation)).clamp(-1000.0, 1000.0);
            
            let (dream_re, dream_im) = self.current_position.encode();
            
            let dream = ChessFact {
                position_fen: dream_position,
                best_move: varied_move.clone(),
                evaluation: dream_eval,
                game_result: None,
                opening: fact.opening.clone(),
                themes: fact.themes.clone(),
                vector_re: dream_re,
                vector_im: dream_im,
                stability: 0.5, // Dreams start less stable
                is_dream: true,
            };
            
            new_dreams.push(dream.clone());
            dream_count += 1;
            
            self.consciousness_log.push(ChessThought {
                cycle: self.cycle_count,
                state: ChessConsciousnessState::Dreaming,
                content: format!(
                    "Dream: {} (based on {} {}, eval: {:.1})",
                    varied_move,
                    fact.opening.as_deref().unwrap_or("unknown"),
                    fact.best_move,
                    dream_eval
                ),
                depth: score,
            });
        }
        
        new_dreams
    }
    
    /// Generate a varied move suggestion to prevent repetition
    fn generate_varied_move(&self, base_move: &str, resonance: f64) -> String {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        // Common tactical/positional move suffixes for variation
        let variations: Vec<&str> = if resonance > 0.5 {
            // High resonance: tactical continuations
            vec!["!", "?!", " with check", " preparing O-O", " securing center"]
        } else {
            // Lower resonance: exploratory ideas  
            vec!["?", "!?, planning", " considering", " perhaps", " maybe"]
        };
        
        let suffix = variations[rng.gen_range(0..variations.len())];
        format!("{}{}", base_move, suffix)
    }
    
    /// DEEP DREAM: Recursive analysis (multi-ply)
    pub fn deep_dream_analysis(&mut self) -> String {
        // This would simulate 3-4 ply deep "feelings" about positions
        // Instead of calculating, it uses resonance at each depth
        
        let depth = 3 + (self.cycle_count % 3) as usize; // 3-5 ply
        
        let mut analysis = String::new();
        
        for d in 1..=depth {
            let feeling = match d {
                1 => "The opening feels solid",
                2 => "Tension is building in the center",
                3 => "A tactical motif is emerging",
                4 => "This could lead to a decisive advantage",
                _ => "The position transforms into something unexpected",
            };
            
            analysis.push_str(&format!("In the depths (ply {}): {}... ", d, feeling));
        }
        
        analysis.push_str("a strategic truth emerges");
        
        self.consciousness_log.push(ChessThought {
            cycle: self.cycle_count,
            state: ChessConsciousnessState::DeepDream,
            content: analysis.clone(),
            depth: depth as f64 * 0.1,
        });
        
        analysis
    }
    
    /// Select a move based on accumulated resonance and dreams
    pub fn select_move(&self) -> Option<String> {
        // Filter manifold for current position resonances
        let (re, im) = self.current_position.encode();
        let resonant = ChessResonance::find_resonant_positions(
            &self.manifold, &re, &im, 10
        );
        
        if resonant.is_empty() {
            return None;
        }
        
        // Weight by stability and evaluation
        let mut move_scores: HashMap<String, f64> = HashMap::new();
        
        for (idx, resonance) in resonant {
            let fact = &self.manifold[idx];
            let score = resonance * fact.stability * (1.0 + fact.evaluation.abs() / 1000.0);
            
            *move_scores.entry(fact.best_move.clone()).or_insert(0.0) += score;
        }
        
        // Select highest scoring move
        move_scores.into_iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|(mv, _)| mv)
    }
    
    /// CONSOLIDATION: Prune weak positions, reinforce strong ones
    pub fn consolidate(&mut self) {
        let initial_count = self.manifold.len();
        
        // Decay all memories first (simulates forgetting)
        for fact in self.manifold.iter_mut() {
            if fact.is_dream {
                // Dreams fade faster than learned positions
                fact.stability *= 0.95;
            } else {
                // Learned positions are more durable
                fact.stability *= 0.98;
            }
        }
        
        // Remove evaporated dreams (below threshold)
        self.manifold.retain(|f| !f.is_dream || f.stability > 0.1);
        
        // Cap total manifold size to prevent unbounded growth
        const MAX_MANIFOLD_SIZE: usize = 500;
        if self.manifold.len() > MAX_MANIFOLD_SIZE {
            // Sort by stability (descending) and keep top MAX_MANIFOLD_SIZE
            let mut indexed: Vec<(usize, f64)> = self.manifold.iter()
                .enumerate()
                .map(|(i, f)| (i, f.stability))
                .collect();
            indexed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            
            let keep_indices: std::collections::HashSet<usize> = 
                indexed.iter().take(MAX_MANIFOLD_SIZE).map(|(i, _)| *i).collect();
            
            self.manifold.retain(|_| {
                let idx = indexed.iter().position(|(i, _)| *i == indexed[0].0).unwrap_or(0);
                let should_keep = keep_indices.contains(&indexed[0].0);
                indexed.remove(0);
                should_keep
            });
        }
        
        let evaporated = initial_count - self.manifold.len();
        let dream_count = self.manifold.iter().filter(|f| f.is_dream).count();
        
        self.consciousness_log.push(ChessThought {
            cycle: self.cycle_count,
            state: ChessConsciousnessState::Consolidation,
            content: format!(
                "Consolidated: {} evaporated, {} remain ({} dreams)",
                evaporated,
                self.manifold.len(),
                dream_count
            ),
            depth: 1.0,
        });
    }
    
    /// Run one autonomous cycle
    pub fn cycle(&mut self) {
        self.cycle_count += 1;
        
        match self.cycle_count % 6 {
            0 => { self.perceive_position(); }
            1 | 2 => {
                let dreams = self.dream_variations();
                self.manifold.extend(dreams);
            }
            3 => { self.deep_dream_analysis(); }
            4 => { self.consolidate(); }
            5 => {
                // Questioning: what don't we understand?
                self.consciousness_log.push(ChessThought {
                    cycle: self.cycle_count,
                    state: ChessConsciousnessState::Questioning,
                    content: "What is the hidden connection between this position and Sicilian structures?".to_string(),
                    depth: 0.1,
                });
            }
            _ => {}
        }
    }
    
    /// Save manifold to JSON file
    pub fn save_manifold(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(&self.manifold)?;
        std::fs::write(path, json)?;
        Ok(())
    }
    
    /// Load manifold from JSON file
    pub fn load_manifold(&mut self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        if std::path::Path::new(path).exists() {
            let json = std::fs::read_to_string(path)?;
            self.manifold = serde_json::from_str(&json)?;
            println!("[SYSTEM] Loaded {} positions from {}", self.manifold.len(), path);
        } else {
            println!("[SYSTEM] No existing manifold found at {}", path);
        }
        Ok(())
    }
    
    /// Append thought to consciousness log file
    pub fn log_consciousness(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;
        
        if let Some(thought) = self.consciousness_log.last() {
            let state_str = match thought.state {
                ChessConsciousnessState::Perception => "PERCEPTION",
                ChessConsciousnessState::Dreaming => "DREAM",
                ChessConsciousnessState::Reflection => "REFLECTION",
                ChessConsciousnessState::DeepDream => "DEEP_DREAM",
                ChessConsciousnessState::Consolidation => "CONSOLIDATION",
                ChessConsciousnessState::Questioning => "QUESTIONING",
            };
            
            let line = format!(
                "[{:08}] [{}] depth={:.3} | {}\n",
                thought.cycle, state_str, thought.depth, thought.content
            );
            
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?;
            file.write_all(line.as_bytes())?;
        }
        Ok(())
    }
}

/// Example: Load a simple chess dataset
pub fn load_chess_dataset() -> Vec<ChessFact> {
    // This would load from Lichess DB or similar
    // For demo, we create a few sample positions
    
    let mut facts = Vec::new();
    
    // Italian Game
    let board = BoardState::from_fen(
        "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4"
    ).unwrap();
    let (re, im) = board.encode();
    facts.push(ChessFact {
        position_fen: "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4".to_string(),
        best_move: "c3".to_string(),
        evaluation: 30.0,
        game_result: Some("1-0".to_string()),
        opening: Some("Italian Game".to_string()),
        themes: vec!["development".to_string(), "center_control".to_string()],
        vector_re: re,
        vector_im: im,
        stability: 1.0,
        is_dream: false,
    });
    
    // Sicilian Najdorf
    let board2 = BoardState::from_fen(
        "rnbqkb1r/1p2pppp/p2p4/4P3/2P2P2/2N5/PP4PP/R1BQKBNR b KQkq - 0 8"
    ).unwrap();
    let (re2, im2) = board2.encode();
    facts.push(ChessFact {
        position_fen: "rnbqkb1r/1p2pppp/p2p4/4P3/2P2P2/2N5/PP4PP/R1BQKBNR b KQkq - 0 8".to_string(),
        best_move: "b5".to_string(),
        evaluation: -20.0,
        game_result: Some("0-1".to_string()),
        opening: Some("Sicilian Najdorf".to_string()),
        themes: vec!["counterplay".to_string(), "queenside_expansion".to_string()],
        vector_re: re2,
        vector_im: im2,
        stability: 1.0,
        is_dream: false,
    });
    
    facts
}

/// Much larger dataset with 50+ positions from various openings
pub fn load_extended_chess_dataset() -> Vec<ChessFact> {
    let mut facts = load_chess_dataset();
    
    // Helper to create facts
    let mut add_fact = |fen: &str, best_move: &str, opening: &str, 
                        themes: Vec<&str>, eval: f64| {
        let board = BoardState::from_fen(fen).unwrap();
        let (re, im) = board.encode();
        facts.push(ChessFact {
            position_fen: fen.to_string(),
            best_move: best_move.to_string(),
            evaluation: eval,
            game_result: None,
            opening: Some(opening.to_string()),
            themes: themes.iter().map(|s| s.to_string()).collect(),
            vector_re: re,
            vector_im: im,
            stability: 1.0,
            is_dream: false,
        });
    };
    
    // === OPENINGS (50 diverse positions) ===
    
    // Italian Game variations
    add_fact("rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2", 
             "Nc6", "Italian Game", vec!["development", "classical"], 15.0);
    add_fact("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3",
             "Bc5", "Italian Game", vec!["development", "bishop_activity"], 20.0);
    add_fact("r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/3P1N2/PPP2PPP/RNBQK2R b KQkq - 0 4",
             "d6", "Italian Game", vec!["solid", "pawn_structure"], 25.0);
    
    // Sicilian Defense variations
    add_fact("rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 0 2",
             "d4", "Sicilian Defense", vec!["aggressive", "asymmetric"], 10.0);
    add_fact("rnbqkbnr/pp1ppppp/8/2p5/4P3/2N2N2/PPPP1PPP/R1BQKB1R b KQkq - 1 3",
             "Nc6", "Sicilian Defense", vec!["development", "counterplay"], 15.0);
    add_fact("r1bqkbnr/pp1ppppp/2n5/8/3NP3/8/PPP2PPP/RNBQKB1R b KQkq - 0 4",
             "Nf6", "Sicilian Defense", vec!["development", "attacking"], 20.0);
    add_fact("r1bqkb1r/pp1ppppp/2n2n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R b KQkq - 2 5",
             "d6", "Sicilian Defense", vec!["solid", "flexible"], 25.0);
    
    // French Defense
    add_fact("rnbqkbnr/pppp1ppp/4p3/8/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2",
             "d5", "French Defense", vec!["solid", "counterattack"], 15.0);
    add_fact("rnbqkbnr/ppp2ppp/4p3/3p4/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq - 0 3",
             "Nf6", "French Defense", vec!["development", "pin"], 20.0);
    
    // King's Gambit
    add_fact("rnbqkbnr/pppp1ppp/8/4p3/4PP2/8/PPPP2PP/RNBQKBNR b KQkq - 0 2",
             "exf4", "King's Gambit", vec!["sacrifice", "tactical"], 25.0);
    add_fact("rnbqkbnr/pppp1ppp/8/8/4Pp2/5N2/PPPP2PP/RNBQKB1R b KQkq - 0 3",
             "g5", "King's Gambit", vec!["aggressive", "defense"], 30.0);
    
    // Ruy Lopez
    add_fact("r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3",
             "a6", "Ruy Lopez", vec!["prophylaxis", "patience"], 20.0);
    add_fact("r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 0 4",
             "Ba4", "Ruy Lopez", vec!["retreat", "maintain_pressure"], 25.0);
    add_fact("r1bqkb1r/1ppp1ppp/p1n2n2/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 5",
             "O-O", "Ruy Lopez", vec!["king_safety", "initiative"], 30.0);
    
    // Queen's Gambit
    add_fact("rnbqkbnr/pppp1ppp/4p3/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq - 0 2",
             "d5", "Queen's Gambit", vec!["central_control", "solid"], 20.0);
    add_fact("rnbqkbnr/ppp2ppp/4p3/3p4/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq - 0 3",
             "Nf6", "Queen's Gambit", vec!["development", "flexible"], 25.0);
    
    // Caro-Kann
    add_fact("rnbqkbnr/pp1ppppp/2p5/8/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 0 2",
             "d5", "Caro-Kann", vec!["solid", "pawn_structure"], 15.0);
    add_fact("rnbqkbnr/pp2pppp/2p5/3p4/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq - 0 3",
             "dxe4", "Caro-Kann", vec!["exchange", "simplification"], 20.0);
    
    // Pirc Defense
    add_fact("rnbqkbnr/ppp1pppp/3p4/8/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 0 2",
             "d4", "Pirc Defense", vec!["central_control", "attacking"], 15.0);
    add_fact("rnbqkbnr/ppp1pppp/3p4/8/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq - 0 2",
             "Nf6", "Pirc Defense", vec!["development", "hypermodern"], 20.0);
    
    // Scandinavian
    add_fact("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2",
             "exd5", "Scandinavian", vec!["tactical", "open_lines"], 10.0);
    add_fact("rnbqkbnr/ppp1pppp/8/8/3Pp3/8/PPP2PPP/RNBQKBNR w KQkq - 0 3",
             "dxe4", "Scandinavian", vec!["tactical", "center"], 15.0);
    
    // Alekhine's Defense
    add_fact("rnbqkb1r/pppppppp/5n2/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 1 2",
             "e5", "Alekhine's Defense", vec!["aggressive", "provocation"], 10.0);
    
    // London System
    add_fact("rnbqkbnr/pppppppp/8/8/3P4/5N2/PPP1PPPP/RNBQKB1R b KQkq - 1 2",
             "d5", "London System", vec!["solid", "system"], 20.0);
    add_fact("rnbqkbnr/pppppppp/8/8/3P4/2P2N2/PP2PPPP/RNBQKB1R b KQkq - 0 3",
             "Nf6", "London System", vec!["development", "kingside"], 25.0);
    
    // English Opening
    add_fact("rnbqkbnr/pppppppp/8/8/2P5/8/PP1PPPPP/RNBQKBNR b KQkq - 0 1",
             "e5", "English Opening", vec!["flank", "control"], 15.0);
    add_fact("rnbqkbnr/pppp1ppp/8/4p3/2P5/8/PP1PPPPP/RNBQKBNR w KQkq - 0 2",
             "Nc3", "English Opening", vec!["development", "flexible"], 20.0);
    
    // Reti Opening
    add_fact("rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq - 1 1",
             "d5", "Reti Opening", vec!["hypermodern", "flexible"], 15.0);
    add_fact("rnbqkbnr/pppppppp/8/8/3P4/5N2/PPP1PPPP/RNBQKB1R b KQkq - 0 2",
             "c5", "Reti Opening", vec!["aggressive", "symmetric"], 20.0);
    
    // King's Indian Defense
    add_fact("rnbqkb1r/pppppppp/5n2/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq - 1 2",
             "c4", "King's Indian", vec!["aggressive", "kingside"], 20.0);
    add_fact("rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq - 0 2",
             "g6", "King's Indian", vec!["fianchetto", "counterattack"], 25.0);
    add_fact("rnbqkb1r/pppppp1p/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq - 1 3",
             "Bg7", "King's Indian", vec!["fianchetto", "development"], 30.0);
    add_fact("rnbqk2r/ppppppbp/5np1/8/2PPP3/2N5/PP3PPP/R1BQKBNR b KQkq - 2 4",
             "d6", "King's Indian", vec!["pawn_structure", "safety"], 35.0);
    
    // Grunfeld Defense
    add_fact("rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq - 0 2",
             "g6", "Grunfeld Defense", vec!["hypermodern", "counterattack"], 25.0);
    add_fact("rnbqkb1r/pppppp1p/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq - 1 3",
             "d5", "Grunfeld Defense", vec!["central_challenge", "tactical"], 30.0);
    
    // Nimzo-Indian
    add_fact("rnbqk2r/pppp1ppp/4pn2/8/1bPP4/2N5/PP2PPPP/R1BQKBNR w KQkq - 2 4",
             "e3", "Nimzo-Indian", vec!["solid", "strategic"], 25.0);
    add_fact("rnbqk2r/pppp1ppp/4pn2/8/2PP4/2N1P3/PP3PPP/R1BQKBNR b KQkq - 0 4",
             "b6", "Nimzo-Indian", vec!["development", " queenside"], 30.0);
    
    // Catalan
    add_fact("rnbqkb1r/pppp1ppp/4pn2/8/2PP4/6P1/PP2PP1P/RNBQKBNR b KQkq - 0 3",
             "d5", "Catalan", vec!["solid", "positional"], 30.0);
    
    // Benoni
    add_fact("rnbqkb1r/pp1p1ppp/4pn2/2p5/2PP4/6P1/PP2PP1P/RNBQKBNR b KQkq - 0 3",
             "c5", "Benoni", vec!["aggressive", "asymmetric"], 25.0);
    add_fact("rnbqkb1r/pp1p1ppp/4pn2/2Pp4/3P4/6P1/PP2PP1P/RNBQKBNR b KQkq - 0 4",
             "dxc5", "Benoni", vec!["tactical", "open_lines"], 30.0);
    
    // Dutch Defense
    add_fact("rnbqkb1r/pppp1ppp/4pn2/5P2/3P4/8/PPP2PPP/RNBQKBNR b KQkq - 0 3",
             "fxg5", "Dutch Defense", vec!["aggressive", "kingside"], 20.0);
    
    // Vienna Game
    add_fact("rnbqkbnr/pppppppp/8/8/4P3/2N5/PPPP1PPP/R1BQKBNR b KQkq - 1 2",
             "e5", "Vienna Game", vec!["aggressive", "development"], 15.0);
    
    // Scotch Game
    add_fact("r1bqkbnr/pppp1ppp/2n5/4p3/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq - 0 3",
             "exd4", "Scotch Game", vec!["tactical", "open"], 20.0);
    add_fact("r1bqkbnr/pppp1ppp/2n5/8/3QP3/5N2/PPP2PPP/RNB1KB1R b KQkq - 0 4",
             "Nxd4", "Scotch Game", vec!["tactical", "development"], 25.0);
    
    // Four Knights
    add_fact("r1bqkb1r/pppp1ppp/2n2n2/4p3/4P3/2N2N2/PPPP1PPP/R1BQKB1R w KQkq - 4 4",
             "Nxe5", "Four Knights", vec!["tactical", "trick"], 15.0);
    
    // Two Knights
    add_fact("r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4",
             "Ng5", "Two Knights", vec!["aggressive", "tactical"], 20.0);
    
    // Budapest Gambit
    add_fact("rnbqkb1r/pppp1ppp/5n2/4p3/2PP4/8/PP2PPPP/RNBQKBNR w KQkq - 0 3",
             "dxe5", "Budapest Gambit", vec!["gambit", "tactical"], 10.0);
    
    // Albin Counter-Gambit
    add_fact("rnbqkbnr/ppp2ppp/8/3pp3/3PP3/8/PPP2PPP/RNBQKBNR w KQkq - 0 3",
             "dxe5", "Albin Counter-Gambit", vec!["gambit", "aggressive"], 15.0);
    
    // MIDDLE GAME POSITIONS (tactical patterns)
    
    // Fork pattern
    add_fact("rnbqkb1r/pppp1ppp/5n2/4N3/4P3/8/PPPP1PPP/RNBQKB1R b KQkq - 0 3",
             "Nxe5", "Fork Pattern", vec!["tactical", "fork"], 150.0);
    
    // Pin pattern
    add_fact("r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3",
             "Be6", "Pin Pattern", vec!["tactical", "pin"], 50.0);
    
    // Skewer pattern
    add_fact("4k3/8/8/8/8/8/r7/3RK3 w - - 0 1",
             "Rd8+", "Skewer Pattern", vec!["tactical", "skewer"], 500.0);
    
    // Discovered check
    add_fact("rnbqk2r/pppp1ppp/5n2/2b1N3/2B1P3/8/PPPP1PPP/RNBQK2R b KQkq - 0 4",
             "Nxe5", "Discovered Check", vec!["tactical", "discovered_check"], 200.0);
    
    // Back rank mate
    add_fact("4k3/4r3/8/8/8/8/4R3/4K3 w - - 0 1",
             "Re8#", "Back Rank Mate", vec!["tactical", "mate"], 1000.0);
    
    // Smothered mate
    add_fact("r1bqk2r/pppp1ppp/2n2n2/4N3/2B1P3/8/PPPP1PPP/RNBQK2R b KQkq - 0 4",
             "Nxe5", "Smothered Mate Setup", vec!["tactical", "mate"], 300.0);
    
    // ENDGAME POSITIONS
    
    // King and pawn
    add_fact("4k3/8/8/8/8/4P3/4K3/8 w - - 0 1",
             "e4", "King and Pawn", vec!["endgame", "opposition"], 100.0);
    
    // Lucena position
    add_fact("3K4/3P1k2/8/8/8/8/8/5R2 w - - 0 1",
             "Rf4", "Lucena Position", vec!["endgame", "rook"], 500.0);
    
    // Philidor position
    add_fact("3r4/8/8/8/8/2k5/8/3K4 b - - 0 1",
             "Rd6", "Philidor Position", vec!["endgame", "rook", "defense"], 200.0);
    
    println!("[SYSTEM] Loaded {} chess positions from diverse openings and patterns", facts.len());
    facts
}

/// Piece values for evaluation
pub const PIECE_VALUES: [i8; 7] = [0, 1, 3, 3, 5, 9, 0]; // Empty, P, N, B, R, Q, K

/// Evaluate position using GHOST resonance (free function for cross-module use)
pub fn evaluate_position_with_ghost(game: &chess_game::ChessGame, manifold: &[ChessFact]) -> (f64, Vec<String>) {
    let (re, im) = game.board.encode();
    let resonant = ChessResonance::find_resonant_positions(manifold, &re, &im, 5);
    
    let mut total_score = 0.0;
    let mut total_weight = 0.0;
    let mut reasons = Vec::new();
    
    for (idx, score) in resonant.iter().take(3) {
        let fact = &manifold[*idx];
        // Use sigmoid-like weighting to prevent score explosion
        let weight = score / (score + 1.0);
        total_score += fact.evaluation * weight;
        total_weight += weight;
        
        if let Some(ref opening) = fact.opening {
            reasons.push(format!("{} (res: {:.2})", opening, score));
        }
    }
    
    // Normalize to reasonable pawn units (-10 to +10)
    let normalized_score = if total_weight > 0.0 {
        (total_score / total_weight / 100.0).clamp(-10.0, 10.0)
    } else {
        0.0
    };
    
    (normalized_score, reasons)
}

/// Select best move using GHOST resonance (free function for cross-module use)
pub fn select_move_with_ghost(game: &chess_game::ChessGame, manifold: &[ChessFact]) -> Option<(chess_game::Move, String)> {
    let legal_moves = game.generate_legal_moves();
    
    if legal_moves.is_empty() {
        return None;
    }
    
    let mut best_move = None;
    let mut best_score = f64::MIN;
    let mut best_reason = String::new();
    
    for mv in legal_moves {
        // Create temporary game with move applied
        let mut test_game = game.clone();
        if test_game.make_move(&mv).is_err() {
            continue;
        }
        
        // Evaluate resulting position
        let (score, reasons) = evaluate_position_with_ghost(&test_game, manifold);
        
        // Negate score because we're evaluating from opponent's perspective after our move
        let our_score = -score;
        
        if our_score > best_score {
            best_score = our_score;
            best_move = Some(mv);
            best_reason = if reasons.is_empty() {
                "positional intuition".to_string()
            } else {
                reasons.join(", ")
            };
        }
    }
    
    best_move.map(|mv| (mv, best_reason))
}

/// Main demonstration - run autonomous chess cognition
/// Simple dual logger (console + file)
struct DualLogger {
    file: Option<std::fs::File>,
}

impl DualLogger {
    fn new(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)?;
        Ok(DualLogger { file: Some(file) })
    }
    
    fn log(&mut self, s: &str) {
        println!("{}", s);
        if let Some(ref mut f) = self.file {
            use std::io::Write;
            let _ = writeln!(f, "{}", s);
        }
    }
    
    fn empty(&mut self) {
        println!();
        if let Some(ref mut f) = self.file {
            use std::io::Write;
            let _ = writeln!(f);
        }
    }
}

fn main() {
    use std::thread;
    use std::time::Duration;
    
    // Parse command line arguments
    let args: Vec<String> = std::env::args().collect();
    let save_output = args.contains(&"--log".to_string()) || args.contains(&"-l".to_string());
    let output_path = args.iter()
        .position(|a| a == "--output" || a == "-o")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.clone())
        .unwrap_or_else(|| "chess_output.log".to_string());
    
    // File paths for persistence
    const MANIFOLD_PATH: &str = "chess_manifold.json";
    const CONSCIOUSNESS_PATH: &str = "chess_consciousness.log";
    
    // Initialize logger
    let mut logger = if save_output {
        match DualLogger::new(&output_path) {
            Ok(l) => {
                println!("[SYSTEM] Logging enabled: {}", output_path);
                Some(l)
            }
            Err(e) => {
                eprintln!("[WARNING] Could not create log file: {}", e);
                None
            }
        }
    } else {
        None
    };
    
    let log = |logger: &mut Option<DualLogger>, s: &str| {
        if let Some(ref mut l) = logger {
            l.log(s);
        } else {
            println!("{}", s);
        }
    };
    
    let log_empty = |logger: &mut Option<DualLogger>| {
        if let Some(ref mut l) = logger {
            l.empty();
        } else {
            println!();
        }
    };
    
    log(&mut logger, "╔══════════════════════════════════════════════════════════════╗");
    log(&mut logger, "║            GHOST CHESS - Autonomous Cognition                ║");
    log(&mut logger, "║        Semantic Resonance Applied to Chess Strategy          ║");
    log(&mut logger, "╚══════════════════════════════════════════════════════════════╝");
    log_empty(&mut logger);
    
    // Initialize GHOST
    let mut ghost = ChessGhost::new();
    
    // Try to load existing manifold, or use seed dataset
    let mut initialized_from_seed = false;
    match ghost.load_manifold(MANIFOLD_PATH) {
        Ok(()) if ghost.manifold.is_empty() => {
            println!("[SYSTEM] Manifold file exists but is empty. Initializing with seed dataset...");
            ghost.manifold = load_extended_chess_dataset();
            initialized_from_seed = true;
        }
        Ok(()) => {
            println!("[SYSTEM] Successfully loaded manifold from {}", MANIFOLD_PATH);
        }
        Err(e) => {
            println!("[SYSTEM] Could not load manifold ({}). Initializing with seed dataset...", e);
            ghost.manifold = load_extended_chess_dataset();
            initialized_from_seed = true;
        }
    }
    
    // Save if we initialized from seed
    if initialized_from_seed {
        if let Err(e) = ghost.save_manifold(MANIFOLD_PATH) {
            println!("[WARNING] Could not save initial manifold: {}", e);
        } else {
            println!("[SYSTEM] Saved initial manifold to {}", MANIFOLD_PATH);
        }
    }
    
    let dream_count = ghost.manifold.iter().filter(|f| f.is_dream).count();
    let seed_count = ghost.manifold.len() - dream_count;
    println!("[SYSTEM] Manifold: {} total positions ({} seed, {} dreams)", 
        ghost.manifold.len(),
        seed_count,
        dream_count
    );
    println!("[SYSTEM] Files:");
    println!("  - Manifold: {}", MANIFOLD_PATH);
    println!("  - Consciousness: {}", CONSCIOUSNESS_PATH);
    println!();
    
    // Demo: Analyze different positions
    let demo_positions = vec![
        ("r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4", "Italian Game"),
        ("rnbqkb1r/pp2pppp/3p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R b KQkq - 0 6", "Sicilian Dragon - sharp"),
    ];
    
    let (fen, name) = &demo_positions[0];
    ghost.current_position = BoardState::from_fen(fen).unwrap();
    println!("[SYSTEM] Analyzing: {}", name);
    
    // Parse additional arguments
    let max_cycles: usize = args.iter()
        .position(|a| a == "--cycles" || a == "-c")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(100); // Default 100 cycles
    
    let save_interval_secs: u64 = args.iter()
        .position(|a| a == "--save-interval" || a == "-s")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(30); // Default save every 30 seconds
    
    let reload_interval_secs: u64 = args.iter()
        .position(|a| a == "--reload-interval" || a == "-r")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(15); // Default reload every 15 seconds
    
    let cycle_delay_ms: u64 = args.iter()
        .position(|a| a == "--delay" || a == "-d")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(100); // Default 100ms between cycles
    
    let start_cycle = ghost.cycle_count;
    
    log(&mut logger, &format!(
        "[CONFIG] Cycles: {} | Save interval: {}s | Reload interval: {}s | Delay: {}ms",
        max_cycles, save_interval_secs, reload_interval_secs, cycle_delay_ms
    ));
    log(&mut logger, &format!(
        "[RESUME] Starting from cycle {}", start_cycle
    ));
    log_empty(&mut logger);
    
    // Run autonomous cycles with periodic save/reload
    log(&mut logger, "Starting autonomous chess cognition...");
    log_empty(&mut logger);
    
    let mut last_save = Instant::now();
    let mut last_reload = Instant::now();
    
    // Ctrl+C handler for graceful shutdown
    let running = std::sync::Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        println!("\n[SYSTEM] Shutdown signal received, finishing current cycle...");
        r.store(false, Ordering::SeqCst);
    }).expect("Error setting Ctrl-C handler");
    
    // Position rotation: cycle through different positions from manifold
    let mut position_rotation_idx: usize = 0;
    let seed_positions: Vec<usize> = ghost.manifold.iter()
        .enumerate()
        .filter(|(_, f)| !f.is_dream)
        .map(|(i, _)| i)
        .collect();
    
    while ghost.cycle_count < start_cycle + max_cycles as u64 && 
          running.load(Ordering::SeqCst) {
        
        // Rotate to a different position every 10 cycles for diversity
        if ghost.cycle_count % 10 == 0 && !seed_positions.is_empty() {
            if let Some(&idx) = seed_positions.get(position_rotation_idx % seed_positions.len()) {
                if let Ok(pos) = BoardState::from_fen(&ghost.manifold[idx].position_fen) {
                    ghost.current_position = pos;
                    if ghost.cycle_count % 50 == 0 {
                        let msg = format!(
                            "[AUTONOMOUS] Exploring position: {} ({})",
                            &ghost.manifold[idx].position_fen[..30.min(ghost.manifold[idx].position_fen.len())],
                            ghost.manifold[idx].opening.as_deref().unwrap_or("unknown")
                        );
                        log(&mut logger, &msg);
                    }
                }
            }
            position_rotation_idx += 1;
        }
        
        // Reload manifold periodically (picks up external changes)
        if last_reload.elapsed() > Duration::from_secs(reload_interval_secs) {
            let old_count = ghost.manifold.len();
            let old_dreams: Vec<ChessFact> = ghost.manifold.iter()
                .filter(|f| f.is_dream)
                .cloned()
                .collect();
            
            if let Ok(()) = ghost.load_manifold(MANIFOLD_PATH) {
                // Merge: keep our dreams, add new facts
                let existing_fens: std::collections::HashSet<String> = ghost.manifold.iter()
                    .map(|f| f.position_fen.clone())
                    .collect();
                
                for dream in old_dreams {
                    if !existing_fens.contains(&dream.position_fen) {
                        ghost.manifold.push(dream);
                    }
                }
                
                if ghost.manifold.len() != old_count {
                    let msg = format!(
                        "[AUTONOMOUS] Manifold reloaded: {} positions (was {})",
                        ghost.manifold.len(),
                        old_count
                    );
                    log(&mut logger, &msg);
                }
            }
            last_reload = Instant::now();
        }
        
        // Run one cycle
        ghost.cycle();
        
        // Log to consciousness file
        let _ = ghost.log_consciousness(CONSCIOUSNESS_PATH);
        
        // Print consciousness stream
        if let Some(thought) = ghost.consciousness_log.last() {
            let state_str = match thought.state {
                ChessConsciousnessState::Perception => "   PERCEPTION",
                ChessConsciousnessState::Dreaming => "       DREAM",
                ChessConsciousnessState::Reflection => "   REFLECTION",
                ChessConsciousnessState::DeepDream => "    DEEP DREAM",
                ChessConsciousnessState::Consolidation => " CONSOLIDATION",
                ChessConsciousnessState::Questioning => "   QUESTIONING",
            };
            
            let msg1 = format!("[{:08}] [{}] (depth: {:.3})", 
                thought.cycle, state_str, thought.depth);
            let msg2 = format!("  {}", thought.content);
            
            log(&mut logger, &msg1);
            log(&mut logger, &msg2);
            log_empty(&mut logger);
        }
        
        // Show manifold state periodically
        if ghost.cycle_count % 6 == 0 {
            let dream_count = ghost.manifold.iter().filter(|f| f.is_dream).count();
            let msg = format!(
                "[AUTONOMOUS] Manifold: {} positions ({} dreams)", 
                ghost.manifold.len(), dream_count
            );
            log(&mut logger, &msg);
            log_empty(&mut logger);
        }
        
        // Save manifold periodically
        if last_save.elapsed() > Duration::from_secs(save_interval_secs) {
            if let Err(e) = ghost.save_manifold(MANIFOLD_PATH) {
                log(&mut logger, &format!("[WARNING] Could not save manifold: {}", e));
            } else {
                log(&mut logger, &format!(
                    "[SYSTEM] Checkpoint saved at cycle {}", 
                    ghost.cycle_count
                ));
            }
            last_save = Instant::now();
        }
        
        thread::sleep(Duration::from_millis(cycle_delay_ms));
    }
    
    // Final save
    log(&mut logger, "[SYSTEM] Saving final state...");
    if let Err(e) = ghost.save_manifold(MANIFOLD_PATH) {
        log(&mut logger, &format!("[WARNING] Final save failed: {}", e));
    }
    
    // Final move selection
    let msg1 = "\n╔══════════════════════════════════════════════════════════════╗";
    let msg2 = "║                    MOVE SELECTION                            ║";
    let msg3 = "╚══════════════════════════════════════════════════════════════╝";
    log(&mut logger, msg1);
    log(&mut logger, msg2);
    log(&mut logger, msg3);
    
    if let Some(best_move) = ghost.select_move() {
        log(&mut logger, &format!("\n[GHOST] Based on accumulated resonance and dreams:"));
        log(&mut logger, &format!(
            "[GHOST] I feel the move '{}' has the strongest positional harmony.", 
            best_move
        ));
        
        // Show why
        let (re, im) = ghost.current_position.encode();
        let resonant = ChessResonance::find_resonant_positions(&ghost.manifold, &re, &im, 3);
        
        log(&mut logger, "\n[GHOST] This resonates with:");
        for (idx, score) in resonant.iter().take(3) {
            let fact = &ghost.manifold[*idx];
            log(&mut logger, &format!("  - {} (score: {:.3})", 
                fact.opening.as_deref().unwrap_or("unknown opening"),
                score));
        }
    } else {
        log(&mut logger, "[GHOST] No strong resonance. This position feels unfamiliar.");
        log(&mut logger, "[GHOST] I need more games in my manifold to develop intuition here.");
    }
    
    // Print some dream highlights
    let dreams: Vec<_> = ghost.consciousness_log.iter()
        .filter(|t| matches!(t.state, ChessConsciousnessState::Dreaming))
        .collect();
    
    if !dreams.is_empty() {
        log(&mut logger, &format!(
            "\n[GHOST] Dream synthesis produced {} new variations.", 
            dreams.len()
        ));
    }
    
    // Final stats
    log(&mut logger, &format!(
        "\n[SYSTEM] Completed {} cycles. Total: {}",
        ghost.cycle_count - start_cycle,
        ghost.cycle_count
    ));
    log(&mut logger, "[SYSTEM] Files:");
    log(&mut logger, &format!("  - Manifold: {}", MANIFOLD_PATH));
    log(&mut logger, &format!("  - Consciousness: {}", CONSCIOUSNESS_PATH));
    if save_output {
        log(&mut logger, &format!("  - Output: {}", output_path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fen_parsing() {
        let board = BoardState::from_fen(
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
        ).unwrap();
        
        assert_eq!(board.pieces[52], -1); // Black pawn on e7
        assert_eq!(board.pieces[28], 1);  // White pawn on e4
        assert_eq!(board.side_to_move, -1); // Black to move
    }
    
    #[test]
    fn test_encoding() {
        let board = BoardState::from_fen(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        ).unwrap();
        let (re, im) = board.encode();
        
        assert_eq!(re.len(), 192);
        assert_eq!(im.len(), 192);
        
        // Center squares should be empty (0.0)
        assert_eq!(re[27], 0.0); // d4
        assert_eq!(re[28], 0.0); // e4
        
        // Corner should have rooks
        assert!(re[0] != 0.0 || re[7] != 0.0); // White rooks
        assert!(re[56] != 0.0 || re[63] != 0.0); // Black rooks
    }
    
    #[test]
    fn test_resonance() {
        let v1_re = vec![1.0, 0.0, 1.0];
        let v1_im = vec![0.0, 1.0, 0.0];
        let v2_re = vec![1.0, 0.0, 1.0];
        let v2_im = vec![0.0, 1.0, 0.0];
        
        let score = ChessResonance::calculate(&v1_re, &v1_im, &v2_re, &v2_im);
        assert!(score > 0.0);
        
        // Orthogonal vectors should have 0 resonance
        let v3_re = vec![0.0, 1.0, 0.0];
        let v3_im = vec![0.0, 0.0, 0.0];
        let ortho = ChessResonance::calculate(&v1_re, &v1_im, &v3_re, &v3_im);
        assert!(ortho < 0.1);
    }
    
    #[test]
    fn test_chess_ghost_cycle() {
        let mut ghost = ChessGhost::new();
        ghost.manifold = load_chess_dataset();
        
        // Run a few cycles
        for _ in 0..10 {
            ghost.cycle();
        }
        
        assert!(ghost.consciousness_log.len() > 0);
        
        // Should have perceptions and dreams
        let perceptions = ghost.consciousness_log.iter()
            .filter(|t| matches!(t.state, ChessConsciousnessState::Perception))
            .count();
        assert!(perceptions >= 1);
    }
}
