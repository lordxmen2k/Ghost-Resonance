//! GHOST with Stockfish Critic - Dual-Process Move Selection
//!
//! System 1 (GHOST): Fast, intuitive, pattern-based
//! System 2 (Stockfish): Slow, analytical, verification
//!
//! Usage:
//!   ./chess_interactive --critic stockfish.exe

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use std::collections::HashMap;

use crate::chess_game::{ChessGame, Move, Color, GameStatus};
use crate::chess_ghost::{ChessFact, ChessResonance};
use crate::chess_audit::{AuditLogger, AuditConfig, AuditEvent};

/// UCI-compatible chess engine interface for the Critic
pub struct UciEngine {
    process: Child,
    reader: BufReader<std::process::ChildStdout>,
    pub name: String,
}

impl UciEngine {
    /// Start a UCI engine
    pub fn new(engine_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut process = Command::new(engine_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        
        let stdout = process.stdout.take().unwrap();
        let reader = BufReader::new(stdout);
        
        let mut engine = UciEngine {
            process,
            reader,
            name: "Unknown".to_string(),
        };
        
        // Initialize UCI
        engine.send("uci")?;
        engine.wait_for("uciok", Duration::from_secs(5))?;
        engine.send("isready")?;
        engine.wait_for("readyok", Duration::from_secs(5))?;
        
        eprintln!("[CRITIC] Connected to {}", engine.name);
        Ok(engine)
    }
    
    /// Send command to engine
    fn send(&mut self, cmd: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(stdin) = self.process.stdin.as_mut() {
            writeln!(stdin, "{}", cmd)?;
            stdin.flush()?;
        }
        Ok(())
    }
    
    /// Wait for specific response
    fn wait_for(&mut self, expected: &str, timeout: Duration) -> Result<String, Box<dyn std::error::Error>> {
        let start = std::time::Instant::now();
        let mut response = String::new();
        
        while start.elapsed() < timeout {
            let mut line = String::new();
            if self.reader.read_line(&mut line)? > 0 {
                response.push_str(&line);
                
                // Extract engine name from id
                if line.starts_with("id name ") {
                    self.name = line[8..].trim().to_string();
                }
                
                if line.contains(expected) {
                    return Ok(response);
                }
            }
        }
        
        Err("Timeout waiting for engine response".into())
    }
    
    /// Evaluate a specific move (not just the position)
    /// Returns evaluation in centipawns from the perspective of side to move
    pub fn evaluate_move(&mut self, fen: &str, move_uci: &str, depth: u32) -> Result<i32, Box<dyn std::error::Error>> {
        // Set position
        self.send(&format!("position fen {}", fen))?;
        
        // Search, but we want to evaluate a specific move
        // We use searchmoves to restrict analysis to just this move
        self.send(&format!("go depth {} searchmoves {}", depth, move_uci))?;
        
        let response = self.wait_for("bestmove", Duration::from_secs(10))?;
        
        // Parse evaluation from info lines
        // Look for the last "score cp" before bestmove
        let mut last_eval: i32 = 0;
        let mut found_move = false;
        
        for line in response.lines() {
            // Check if this info line is about our move
            if line.contains(&format!(" pv {}", move_uci)) || line.contains(&format!(" currmove {}", move_uci)) {
                found_move = true;
            }
            
            if line.contains("score cp ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(idx) = parts.iter().position(|&x| x == "cp") {
                    if let Some(cp_str) = parts.get(idx + 1) {
                        if let Ok(cp) = cp_str.parse::<i32>() {
                            last_eval = cp;
                        }
                    }
                }
            }
            
            // Also check for mate scores
            if line.contains("score mate ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(idx) = parts.iter().position(|&x| x == "mate") {
                    if let Some(mate_str) = parts.get(idx + 1) {
                        if let Ok(mate_in) = mate_str.parse::<i32>() {
                            // Convert mate distance to high centipawn score
                            last_eval = if mate_in > 0 { 10000 - mate_in * 10 } else { -10000 - mate_in * 10 };
                        }
                    }
                }
            }
        }
        
        if !found_move {
            // Move might be illegal, return very bad eval
            return Ok(-10000);
        }
        
        Ok(last_eval)
    }
    
    /// Get evaluation of the position (best move)
    pub fn get_best_move_eval(&mut self, fen: &str, depth: u32) -> Result<(String, i32), Box<dyn std::error::Error>> {
        self.send(&format!("position fen {}", fen))?;
        self.send(&format!("go depth {}", depth))?;
        
        let response = self.wait_for("bestmove", Duration::from_secs(10))?;
        
        let mut best_move = String::new();
        let mut eval = 0i32;
        
        for line in response.lines() {
            if line.starts_with("bestmove ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    best_move = parts[1].to_string();
                }
            }
            
            if line.contains("score cp ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(idx) = parts.iter().position(|&x| x == "cp") {
                    if let Some(cp_str) = parts.get(idx + 1) {
                        if let Ok(cp) = cp_str.parse::<i32>() {
                            eval = cp;
                        }
                    }
                }
            }
        }
        
        Ok((best_move, eval))
    }
}

impl Drop for UciEngine {
    fn drop(&mut self) {
        let _ = self.send("quit");
        let _ = self.process.wait();
    }
}

/// A move candidate with dual-process evaluation
#[derive(Clone, Debug)]
pub struct MoveCandidate {
    pub mv: Move,
    pub ghost_reason: String,
    pub ghost_resonance: f64,
    pub stockfish_eval: i32,
    pub is_verified: bool,
    pub opening: String,
}

/// Cognitive dissonance between GHOST and Critic
#[derive(Clone, Debug)]
pub enum CognitiveDissonance {
    /// GHOST and Stockfish agree
    Harmony {
        move_uci: String,
        ghost_resonance: f64,
        engine_eval: i32,
        confidence: f64,
    },
    /// GHOST wanted a move that Stockfish says is bad
    Dissonance {
        ghost_move: String,
        ghost_resonance: f64,
        engine_move: String,
        engine_eval: i32,
        ghost_eval: i32,
        delta: i32,
    },
    /// Stockfish overruled GHOST's top choice
    Override {
        rejected_ghost_move: String,
        rejected_reason: String,
        selected_move: String,
        selected_reason: String,
        eval_difference: i32,
    },
}

/// Dual-process move selector
pub struct DualProcessEngine {
    pub stockfish: UciEngine,
    pub audit: Option<AuditLogger>,
    pub verification_depth: u32,
    pub dissonance_threshold: i32,  // Centipawns - when to consider moves "equivalent"
    pub blunder_threshold: i32,     // Centipawns - when a move is considered a blunder
}

impl DualProcessEngine {
    /// Create new dual-process engine
    pub fn new(engine_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let stockfish = UciEngine::new(engine_path)?;
        
        Ok(DualProcessEngine {
            stockfish,
            audit: None,
            verification_depth: 15,
            dissonance_threshold: 50,   // 0.5 pawns
            blunder_threshold: 200,     // 2 pawns
        })
    }
    
    /// Set audit logger
    pub fn with_audit(mut self, audit: AuditLogger) -> Self {
        self.audit = Some(audit);
        self
    }
    
    /// Select move with Stockfish oversight
    pub fn select_move_with_critic(
        &mut self,
        game: &ChessGame,
        manifold: &[ChessFact],
        ghost_color: Color,
    ) -> Option<(Move, String)> {
        // Step 1: Get GHOST's top candidates (System 1)
        let mut candidates = self.get_ghost_candidates(game, manifold, ghost_color, 5);
        
        if candidates.is_empty() {
            eprintln!("[CRITIC] Warning: No GHOST candidates found");
            return None;
        }
        
        eprintln!("[GHOST] Generated {} candidate moves", candidates.len());
        
        // Step 2: Evaluate each with Stockfish (System 2)
        let fen = game.to_fen();
        let side = if game.board.side_to_move == 1 { "White" } else { "Black" };
        
        for candidate in &mut candidates {
            let uci = format!("{}{}", candidate.mv.from.to_uci(), candidate.mv.to.to_uci());
            
            match self.stockfish.evaluate_move(&fen, &uci, self.verification_depth) {
                Ok(eval) => {
                    candidate.stockfish_eval = eval;
                    // Verify if within threshold of best possible
                    candidate.is_verified = true; // Will check after finding best
                }
                Err(e) => {
                    eprintln!("[CRITIC] Error evaluating {}: {}", uci, e);
                    candidate.stockfish_eval = -10000; // Treat as illegal/terrible
                    candidate.is_verified = false;
                }
            }
        }
        
        // Step 3: Find best evaluation
        let best_eval = candidates.iter()
            .map(|c| c.stockfish_eval)
            .max()
            .unwrap_or(-10000);
        
        // Mark moves as verified if they're close to best
        for c in &mut candidates {
            let delta = best_eval - c.stockfish_eval;
            c.is_verified = delta <= self.dissonance_threshold;
        }
        
        // Step 4: Select best verified move by resonance
        // Filter to verified moves first
        let verified: Vec<_> = candidates.iter()
            .filter(|c| c.is_verified)
            .collect();
        
        let selected = if !verified.is_empty() {
            // Pick highest resonance among verified
            verified.iter()
                .max_by(|a, b| a.ghost_resonance.partial_cmp(&b.ghost_resonance).unwrap())
                .copied()
                .unwrap()
        } else {
            // No verified moves - pick best eval (safety first)
            candidates.iter()
                .max_by(|a, b| a.stockfish_eval.cmp(&b.stockfish_eval))
                .unwrap()
        };
        
        // Step 5: Log cognitive dissonance
        self.log_dissonance(&candidates, selected, &fen);
        
        // Step 6: Build rationale
        let uci = format!("{}{}", selected.mv.from.to_uci(), selected.mv.to.to_uci());
        
        let (status, reason) = if selected.is_verified {
            if selected.ghost_resonance == candidates.iter()
                .filter(|c| c.is_verified)
                .map(|c| c.ghost_resonance)
                .fold(0.0f64, |a, b| a.max(b)) 
            {
                ("HARMONY", "GHOST's top choice verified by engine")
            } else {
                ("COMPROMISE", "Verified move with best resonance")
            }
        } else {
            ("OVERRIDE", "No verified moves - selected best engine eval")
        };
        
        let rationale = format!(
            "{} | {} (GHOST: {:.2}, Engine: {:+.2}) | {}",
            status,
            selected.ghost_reason,
            selected.ghost_resonance,
            selected.stockfish_eval as f64 / 100.0,
            reason
        );
        
        eprintln!("[CRITIC] Selected: {} | Eval: {:+.2} | {}", 
            uci, selected.stockfish_eval as f64 / 100.0, status);
        
        Some((selected.mv.clone(), rationale))
    }
    
    /// Get GHOST's top N candidate moves
    fn get_ghost_candidates(
        &self,
        game: &ChessGame,
        manifold: &[ChessFact],
        ghost_color: Color,
        top_n: usize,
    ) -> Vec<MoveCandidate> {
        use crate::chess_game::Piece;
        use rand::seq::SliceRandom;
        
        let legal_moves = game.generate_legal_moves();
        
        if legal_moves.is_empty() {
            return Vec::new();
        }
        
        // Filter to GHOST's color
        let ghost_legal: Vec<_> = legal_moves.into_iter()
            .filter(|mv| {
                match game.board.pieces[mv.from.0 as usize] {
                    piece if piece > 0 && ghost_color == Color::White => true,
                    piece if piece < 0 && ghost_color == Color::Black => true,
                    _ => false,
                }
            })
            .collect();
        
        if ghost_legal.is_empty() {
            return Vec::new();
        }
        
        // Get position encoding
        let (re, im) = game.board.encode();
        let resonant = ChessResonance::find_resonant_positions(manifold, &re, &im, 15);
        
        // Build move suggestions
        let mut suggestions: HashMap<String, (f64, String)> = HashMap::new();
        let legal_ucis: Vec<String> = ghost_legal.iter()
            .map(|m| format!("{}{}", m.from.to_uci(), m.to.to_uci()))
            .collect();
        
        for (idx, resonance) in resonant {
            let fact = &manifold[idx];
            let uci_move = &fact.best_move;
            if uci_move.is_empty() { continue; }
            
            // Clean move
            let clean: String = uci_move.chars()
                .take_while(|c| c.is_ascii_alphabetic() || c.is_ascii_digit())
                .collect();
            
            if clean.is_empty() { continue; }
            
            let score = resonance * fact.stability * (1.0 + fact.evaluation.abs() / 1000.0);
            let opening = fact.opening.clone().unwrap_or_else(|| "positional".to_string());
            
            // Direct UCI match
            if clean.len() == 4 && legal_ucis.contains(&clean) {
                suggestions.entry(clean)
                    .and_modify(|(s, r)| { if score > *s { *s = score; *r = opening.clone(); } })
                    .or_insert((score, opening));
                continue;
            }
            
            // Algebraic - extract destination
            let chars: Vec<char> = clean.chars().collect();
            if chars.len() >= 2 {
                let last2: String = chars[chars.len()-2..].iter().collect();
                let file = last2.chars().next().unwrap();
                let rank = last2.chars().nth(1).unwrap();
                if file >= 'a' && file <= 'h' && rank >= '1' && rank <= '8' {
                    for uci in &legal_ucis {
                        if uci.len() >= 4 && &uci[2..4] == last2.as_str() {
                            suggestions.entry(uci.clone())
                                .and_modify(|(s, r)| { if score > *s { *s = score; *r = opening.clone(); } })
                                .or_insert((score, opening.clone()));
                        }
                    }
                }
            }
        }
        
        // Build candidates
        let mut candidates: Vec<MoveCandidate> = ghost_legal.into_iter()
            .map(|mv| {
                let uci = format!("{}{}", mv.from.to_uci(), mv.to.to_uci());
                let (resonance, opening) = suggestions.get(&uci)
                    .cloned()
                    .unwrap_or((0.1, "novel".to_string()));
                
                MoveCandidate {
                    mv,
                    ghost_reason: format!("{}", opening),
                    ghost_resonance: resonance,
                    stockfish_eval: 0,
                    is_verified: false,
                    opening,
                }
            })
            .collect();
        
        // Sort by resonance and take top N
        candidates.sort_by(|a, b| b.ghost_resonance.partial_cmp(&a.ghost_resonance).unwrap());
        candidates.truncate(top_n);
        
        candidates
    }
    
    /// Log cognitive dissonance between GHOST and Critic
    fn log_dissonance(
        &mut self,
        candidates: &[MoveCandidate],
        selected: &MoveCandidate,
        fen: &str,
    ) {
        if let Some(ref mut audit) = self.audit {
            let best_ghost = candidates.iter()
                .max_by(|a, b| a.ghost_resonance.partial_cmp(&b.ghost_resonance).unwrap())
                .unwrap();
            
            let selected_uci = format!("{}{}", selected.mv.from.to_uci(), selected.mv.to.to_uci());
            let best_ghost_uci = format!("{}{}", best_ghost.mv.from.to_uci(), best_ghost.mv.to.to_uci());
            
            // Check if we overruled GHOST's top choice
            if selected_uci != best_ghost_uci && best_ghost.stockfish_eval < selected.stockfish_eval - self.dissonance_threshold {
                // This is an override - GHOST's intuition was wrong
                let eval_delta = selected.stockfish_eval - best_ghost.stockfish_eval;
                
                eprintln!("[DISSONANCE] GHOST wanted {} (res: {:.2}, eval: {:+.2})",
                    best_ghost_uci, best_ghost.ghost_resonance, best_ghost.stockfish_eval as f64 / 100.0);
                eprintln!("[DISSONANCE] Critic selected {} (res: {:.2}, eval: {:+.2})",
                    selected_uci, selected.ghost_resonance, selected.stockfish_eval as f64 / 100.0);
                
                audit.log_event(AuditEvent::CognitiveDissonance {
                    position_fen: fen.to_string(),
                    ghost_top_move: best_ghost_uci.clone(),
                    ghost_top_resonance: best_ghost.ghost_resonance,
                    ghost_top_eval: best_ghost.stockfish_eval,
                    selected_move: selected_uci.clone(),
                    selected_eval: selected.stockfish_eval,
                    eval_delta,
                    override_reason: format!("GHOST suggested {} (eval: {:+.2}), Critic selected {} (eval: {:+.2})",
                        best_ghost_uci, best_ghost.stockfish_eval as f64 / 100.0, 
                        selected_uci, selected.stockfish_eval as f64 / 100.0),
                });
            } else if selected.ghost_resonance > 0.5 {
                // Harmony - GHOST and Critic agree on a good move
                let confidence = selected.ghost_resonance * (1.0 + selected.stockfish_eval as f64 / 1000.0).min(1.0);
                
                eprintln!("[HARMONY] GHOST and Critic agree on {} (res: {:.2}, eval: {:+.2})",
                    selected_uci, selected.ghost_resonance, selected.stockfish_eval as f64 / 100.0);
                
                audit.log_event(AuditEvent::CognitiveHarmony {
                    position_fen: fen.to_string(),
                    ghost_move: selected_uci.clone(),
                    ghost_resonance: selected.ghost_resonance,
                    engine_eval: selected.stockfish_eval,
                    confidence,
                    rationale: format!("GHOST and engine agree on {} (eval: {:+.2})", 
                        selected_uci, selected.stockfish_eval as f64 / 100.0),
                });
            }
        }
    }
}
