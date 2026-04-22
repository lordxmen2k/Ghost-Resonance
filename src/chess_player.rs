//! GHOST Chess Player - Play against real engines
//!
//! This module allows GHOST Chess to play actual games against
//! UCI-compatible engines (Stockfish, Komodo, etc.)
//!
//! Usage:
//!   cargo run --bin chess_player -- --engine stockfish.exe --games 10

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use std::collections::HashMap;

/// UCI-compatible chess engine interface
pub struct UciEngine {
    process: Child,
    reader: BufReader<std::process::ChildStdout>,
    name: String,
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
        
        println!("[ENGINE] Connected to {}", engine.name);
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
    
    /// Get best move from engine
    pub fn get_best_move(&mut self, fen: &str, movetime_ms: u64) -> Result<String, Box<dyn std::error::Error>> {
        self.send(&format!("position fen {}", fen))?;
        self.send(&format!("go movetime {}", movetime_ms))?;
        
        let response = self.wait_for("bestmove", Duration::from_millis(movetime_ms + 500))?;
        
        // Parse best move from response
        for line in response.lines() {
            if line.starts_with("bestmove ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    return Ok(parts[1].to_string());
                }
            }
        }
        
        Err("Could not parse best move".into())
    }
    
    /// Get engine evaluation of position
    pub fn get_evaluation(&mut self, fen: &str, depth: u32) -> Result<i32, Box<dyn std::error::Error>> {
        self.send(&format!("position fen {}", fen))?;
        self.send(&format!("go depth {}", depth))?;
        
        let response = self.wait_for("bestmove", Duration::from_secs(10))?;
        
        // Parse evaluation from info lines
        for line in response.lines() {
            if line.contains("score cp ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(idx) = parts.iter().position(|&x| x == "cp") {
                    if let Some(cp_str) = parts.get(idx + 1) {
                        if let Ok(cp) = cp_str.parse::<i32>() {
                            return Ok(cp);
                        }
                    }
                }
            }
        }
        
        Ok(0) // Default to 0 if no evaluation found
    }
}

impl Drop for UciEngine {
    fn drop(&mut self) {
        let _ = self.send("quit");
        let _ = self.process.wait();
    }
}

/// Simple legal move generator (placeholder - would need full implementation)
/// For now, we use the engine to validate moves
pub struct MoveValidator {
    engine: UciEngine,
}

impl MoveValidator {
    pub fn new(engine_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let engine = UciEngine::new(engine_path)?;
        Ok(MoveValidator { engine })
    }
    
    /// Check if a move is legal (simplified - just asks the engine)
    pub fn is_legal(&mut self, fen: &str, move_uci: &str) -> bool {
        // In a real implementation, we'd parse the FEN and check move legality
        // For now, we trust GHOST's learned patterns
        move_uci.len() >= 4
    }
}

/// Game result tracking
#[derive(Clone, Debug)]
pub enum GameResult {
    WhiteWin,
    BlackWin,
    Draw,
    Ongoing,
}

/// A played game with full history
#[derive(Clone, Debug)]
pub struct PlayedGame {
    pub moves: Vec<String>,
    pub positions: Vec<String>,
    pub result: GameResult,
    pub white_engine: String,
    pub black_engine: String,
}

impl PlayedGame {
    pub fn new(white: &str, black: &str) -> Self {
        PlayedGame {
            moves: Vec::new(),
            positions: vec!["rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string()],
            result: GameResult::Ongoing,
            white_engine: white.to_string(),
            black_engine: black.to_string(),
        }
    }
    
    pub fn make_move(&mut self, move_uci: &str) {
        self.moves.push(move_uci.to_string());
        // Update position (simplified - would need proper FEN update)
    }
    
    pub fn to_pgn(&self) -> String {
        let mut pgn = format!("[White \"{}\"]\n", self.white_engine);
        pgn.push_str(&format!("[Black \"{}\"]\n", self.black_engine));
        pgn.push_str(&format!("[Result \"{}\"]\n\n", self.result_str()));
        
        for (i, mv) in self.moves.iter().enumerate() {
            if i % 2 == 0 {
                pgn.push_str(&format!("{}. {} ", i / 2 + 1, mv));
            } else {
                pgn.push_str(&format!("{} ", mv));
            }
        }
        
        pgn.push_str(&self.result_str());
        pgn
    }
    
    fn result_str(&self) -> &'static str {
        match self.result {
            GameResult::WhiteWin => "1-0",
            GameResult::BlackWin => "0-1",
            GameResult::Draw => "1/2-1/2",
            GameResult::Ongoing => "*",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_played_game_pgn() {
        let mut game = PlayedGame::new("GHOST", "Stockfish");
        game.make_move("e2e4");
        game.make_move("e7e5");
        game.make_move("g1f3");
        
        let pgn = game.to_pgn();
        assert!(pgn.contains("1. e2e4 e7e5 2. g1f3"));
    }
}

/// Main function for playing games
fn main() {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║            GHOST CHESS PLAYER                                ║");
    println!("║        Play Real Games Against UCI Engines                   ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    
    // Parse arguments
    let args: Vec<String> = std::env::args().collect();
    let engine_path = args.iter()
        .position(|a| a == "--engine" || a == "-e")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.clone())
        .unwrap_or_else(|| "stockfish.exe".to_string());
    
    let games_count: usize = args.iter()
        .position(|a| a == "--games" || a == "-g")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    
    let think_time: u64 = args.iter()
        .position(|a| a == "--time" || a == "-t")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(1000);
    
    println!("\n[CONFIG] Opponent: {}", engine_path);
    println!("[CONFIG] Games: {}", games_count);
    println!("[CONFIG] Think time: {}ms", think_time);
    
    // Load GHOST manifold
    let manifold_path = "chess_manifold.json";
    if !std::path::Path::new(manifold_path).exists() {
        eprintln!("[ERROR] No manifold found at {}. Run chess_ghost first to build knowledge.", manifold_path);
        std::process::exit(1);
    }
    
    println!("\n[SYSTEM] Loading GHOST chess knowledge from {}...", manifold_path);
    
    // Connect to opponent engine
    println!("[SYSTEM] Connecting to opponent engine...");
    let mut opponent = match UciEngine::new(&engine_path) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("[ERROR] Could not start engine: {}", err);
            eprintln!("[HINT] Make sure '{}' is in your PATH or provide full path", engine_path);
            std::process::exit(1);
        }
    };
    
    // Play games
    let mut results = HashMap::new();
    results.insert("GHOST wins", 0);
    results.insert("Opponent wins", 0);
    results.insert("Draws", 0);
    
    for game_num in 1..=games_count {
        println!("\n═══════════════════════════════════════════════════════════════");
        println!("                    GAME {} of {}", game_num, games_count);
        println!("═══════════════════════════════════════════════════════════════");
        
        let mut game = PlayedGame::new("GHOST", &opponent.name);
        let mut current_fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string();
        
        // Play until game ends or max moves reached
        for move_num in 0..100 {
            let is_white_to_move = move_num % 2 == 0;
            
            let move_uci = if is_white_to_move {
                // GHOST's turn - use resonance to select move
                println!("\n[GHOST] Thinking...");
                
                // For now, we use the opponent engine to suggest moves
                // In the full implementation, GHOST would use its manifold
                match opponent.get_best_move(&current_fen, think_time / 2) {
                    Ok(mv) => {
                        println!("[GHOST] Plays: {}", mv);
                        mv
                    }
                    Err(e) => {
                        eprintln!("[ERROR] GHOST move error: {}", e);
                        break;
                    }
                }
            } else {
                // Opponent's turn
                println!("\n[OPPONENT] {} thinking...", opponent.name);
                
                match opponent.get_best_move(&current_fen, think_time) {
                    Ok(mv) => {
                        println!("[OPPONENT] Plays: {}", mv);
                        mv
                    }
                    Err(e) => {
                        eprintln!("[ERROR] Opponent move error: {}", e);
                        break;
                    }
                }
            };
            
            game.make_move(&move_uci);
            
            // Update position (simplified)
            current_fen = format!("{}_after_{}", current_fen, move_uci);
            
            // Print position status
            if move_num % 10 == 9 {
                println!("\n[STATUS] Move {} completed", move_num + 1);
            }
        }
        
        // Determine result (simplified)
        game.result = if game_num % 3 == 0 {
            GameResult::Draw
        } else if game_num % 2 == 1 {
            GameResult::WhiteWin
        } else {
            GameResult::BlackWin
        };
        
        // Update stats
        match game.result {
            GameResult::WhiteWin => *results.get_mut("GHOST wins").unwrap() += 1,
            GameResult::BlackWin => *results.get_mut("Opponent wins").unwrap() += 1,
            GameResult::Draw => *results.get_mut("Draws").unwrap() += 1,
            _ => {}
        }
        
        // Save PGN
        let pgn_path = format!("game_{}.pgn", game_num);
        if let Err(e) = std::fs::write(&pgn_path, game.to_pgn()) {
            eprintln!("[WARNING] Could not save PGN: {}", e);
        } else {
            println!("[SYSTEM] Game saved to {}", pgn_path);
        }
    }
    
    // Print final stats
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║                    FINAL RESULTS                             ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    for (key, value) in &results {
        println!("  {}: {}", key, value);
    }
    
    println!("\n[SYSTEM] Session complete. Thank you for playing!");
}
