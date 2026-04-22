//! GHOST Chess Interactive - Play against GHOST in your terminal
//!
//! This is the killer demo for VCs - an interactive chess game where
//! GHOST explains its thinking and plays with personality.
//!
//! Usage: cargo run --bin chess_interactive
//!
//! With Stockfish Critic (dual-process mode):
//!   ./chess_interactive --critic stockfish.exe

use std::io::{self, Write};
use std::time::Duration;
use std::thread;
use std::env;

// Import our chess modules
mod chess_audit;
mod chess_critic;
mod chess_game;
mod chess_ghost;

use chess_game::{ChessGame, GameStatus, Color};
use chess_ghost::{load_extended_chess_dataset, ChessFact, ChessResonance};
use chess_audit::{AuditLogger, AuditConfig};
use chess_critic::{DualProcessEngine, UciEngine};

/// ASCII art chess pieces
const PIECES: [(char, &str); 12] = [
    ('K', "♚"), ('Q', "♛"), ('R', "♜"), ('B', "♝"), ('N', "♞"), ('P', "♟"),
    ('k', "♚"), ('q', "♛"), ('r', "♜"), ('b', "♝"), ('n', "♞"), ('p', "♟"),
];

/// Render the board - no background colors, just fg colors for pieces
fn render_board(game: &ChessGame, last_move: Option<(String, String)>) {
    println!("\n     a     b     c     d     e     f     g     h");
    println!("  ┌─────┬─────┬─────┬─────┬─────┬─────┬─────┬─────┐");

    for rank in (0..8).rev() {
        print!("{} │", rank + 1);
        for file in 0..8 {
            let sq = (rank * 8 + file) as usize;
            let piece = game.board.pieces[sq];

            let is_highlight = if let Some((from, to)) = &last_move {
                let sq_alg = format!("{}{}", (b'a' + file as u8) as char, rank + 1);
                sq_alg == *from || sq_alg == *to
            } else {
                false
            };

            if piece == 0 {
                let is_light = (rank + file) % 2 != 0;
                if is_highlight {
                    print!("\x1b[1;33m  ·  \x1b[0m│"); // 5 chars: "  ·  "
                } else if is_light {
                    print!("     │");                   // 5 chars
                } else {
                    print!("\x1b[2;37m  ·  \x1b[0m│"); // 5 chars: "  ·  "
                }
            } else {
                let piece_char = piece_to_char(piece);
                let unicode = char_to_unicode(piece_char);
                let fg = if piece > 0 {
                    "\x1b[1;97m"  // bold bright white for white pieces
                } else {
                    "\x1b[1;33m"  // bold bright yellow for black pieces
                };
                // Chess glyphs are 2 columns wide in most terminals.
                // Cell = 1 space + glyph(2) + 2 spaces = 5 visible cols.
                if is_highlight {
                    print!("\x1b[42m {}{}\x1b[0m   │", fg, unicode); // 1 + glyph(1) + 3 = 5
                } else {
                    print!(" {}{}   \x1b[0m│", fg, unicode);          // 1 + glyph(1) + 3 = 5
                }
            }
        }
        println!(" {}", rank + 1);

        if rank > 0 {
            println!("  ├─────┼─────┼─────┼─────┼─────┼─────┼─────┼─────┤");
        }
    }

    println!("  └─────┴─────┴─────┴─────┴─────┴─────┴─────┴─────┘");
    println!("     a     b     c     d     e     f     g     h\n");
}

fn piece_to_char(piece: i8) -> char {
    match piece.abs() {
        1 => if piece > 0 { 'P' } else { 'p' },
        2 => if piece > 0 { 'N' } else { 'n' },
        3 => if piece > 0 { 'B' } else { 'b' },
        4 => if piece > 0 { 'R' } else { 'r' },
        5 => if piece > 0 { 'Q' } else { 'q' },
        6 => if piece > 0 { 'K' } else { 'k' },
        _ => '?',
    }
}

fn char_to_unicode(c: char) -> &'static str {
    PIECES.iter()
        .find(|(p, _)| *p == c)
        .map(|(_, u)| *u)
        .unwrap_or("?")
}

/// GHOST's thinking process (with animation)
fn ghost_thinks(game: &ChessGame, manifold: &[ChessFact], ghost_color: Color) -> Option<(String, String)> {
    println!("\n\x1b[36m[GHOST] Contemplating the position...\x1b[0m");
    
    // Animate thinking
    let thoughts = [
        "Scanning manifold for resonance patterns...",
        "Dreaming of tactical possibilities...",
        "Feeling the position's strategic character...",
        "Evaluating resonance with master games...",
    ];
    
    for thought in thoughts.iter() {
        print!("\r\x1b[36m[GHOST] {}\x1b[0m", thought);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(800));
    }
    println!();
    
    // Get GHOST's evaluation
    let (score, reasons) = evaluate_position_with_ghost(&game, manifold);
    
    if !reasons.is_empty() {
        println!("\x1b[36m[GHOST] This position resonates with: {}\x1b[0m", reasons.join(", "));
    }
    
    if score > 1.0 {
        println!("\x1b[32m[GHOST] Feels like a winning position (eval: +{:.2})\x1b[0m", score);
    } else if score < -1.0 {
        println!("\x1b[31m[GHOST] Feels challenging (eval: {:.2})\x1b[0m", score);
    } else {
        println!("\x1b[33m[GHOST] Feels balanced (eval: {:.2})\x1b[0m", score);
    }
    
    thread::sleep(Duration::from_millis(500));
    
    // Select move for GHOST's color
    if let Some((mv, reason)) = select_move_with_ghost(&game, manifold, ghost_color) {
        let uci = format!("{}{}", mv.from.to_uci(), mv.to.to_uci());
        println!("\x1b[36m[GHOST] I choose {} because: {}\x1b[0m\n", uci, reason);
        Some((uci, reason))
    } else {
        println!("\x1b[31m[GHOST] No legal moves found!\x1b[0m");
        None
    }
}

/// Parse command-line arguments
struct Args {
    critic_engine: Option<String>,
}

fn parse_args() -> Args {
    let args: Vec<String> = env::args().collect();
    let mut critic_engine = None;
    
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--critic" => {
                if i + 1 < args.len() {
                    critic_engine = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    eprintln!("Error: --critic requires an engine path");
                    std::process::exit(1);
                }
            }
            "--help" | "-h" => {
                println!("GHOST Chess Interactive");
                println!();
                println!("Usage: chess_interactive [OPTIONS]");
                println!();
                println!("Options:");
                println!("  --critic <ENGINE>    Enable dual-process mode with Stockfish critic");
                println!("  --help, -h           Show this help message");
                println!();
                println!("Examples:");
                println!("  chess_interactive                    # Pure GHOST mode");
                println!("  chess_interactive --critic stockfish # GHOST with oversight");
                std::process::exit(0);
            }
            _ => {
                i += 1;
            }
        }
    }
    
    Args { critic_engine }
}

/// Main interactive game
fn main() {
    // Parse command-line arguments
    let args = parse_args();
    
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║           GHOST CHESS - Interactive Demo                     ║");
    println!("║                                                              ║");
    println!("║  Play against GHOST and witness resonance-based cognition    ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    
    // Optional: Initialize dual-process engine with Stockfish critic
    let mut dual_engine: Option<DualProcessEngine> = if let Some(engine_path) = &args.critic_engine {
        println!("\n[SYSTEM] Initializing dual-process mode...");
        match DualProcessEngine::new(engine_path) {
            Ok(engine) => {
                println!("[SYSTEM] ✓ Stockfish Critic connected");
                println!("[SYSTEM] Mode: GHOST (intuition) + Stockfish (verification)");
                Some(engine)
            }
            Err(e) => {
                println!("\x1b[31m[WARNING] Could not connect to Stockfish: {}\x1b[0m", e);
                println!("[SYSTEM] Falling back to pure GHOST mode");
                None
            }
        }
    } else {
        println!("\n[SYSTEM] Mode: Pure GHOST (artistic/intuitive)");
        println!("[SYSTEM] Tip: Use --critic stockfish for verified play");
        None
    };
    
    // Load GHOST knowledge - prefer saved manifold, fall back to seed dataset
    println!("\n[SYSTEM] Loading GHOST chess knowledge base...");
    const MANIFOLD_PATH: &str = "chess_manifold.json";
    
    let manifold: Vec<ChessFact> = if std::path::Path::new(MANIFOLD_PATH).exists() {
        match std::fs::read_to_string(MANIFOLD_PATH) {
            Ok(json) => match serde_json::from_str(&json) {
                Ok(loaded) => {
                    let facts: Vec<ChessFact> = loaded;
                    let seed_count = facts.iter().filter(|f| !f.is_dream).count();
                    let dream_count = facts.iter().filter(|f| f.is_dream).count();
                    println!("[SYSTEM] Loaded trained manifold: {} total ({} seed + {} dreams)", 
                             facts.len(), seed_count, dream_count);
                    facts
                }
                Err(e) => {
                    println!("[WARNING] Could not parse manifold: {}. Using seed dataset.", e);
                    load_extended_chess_dataset()
                }
            }
            Err(e) => {
                println!("[WARNING] Could not read manifold: {}. Using seed dataset.", e);
                load_extended_chess_dataset()
            }
        }
    } else {
        println!("\x1b[33m[WARNING] No trained manifold found (run 'chess_ghost' to train).\x1b[0m");
        println!("[SYSTEM] Using seed dataset for now...");
        load_extended_chess_dataset()
    };
    
    println!("[SYSTEM] Ready to play with {} positions", manifold.len());
    
    // Ask player color
    println!("\nSelect your color:");
    println!("  1. White (you move first)");
    println!("  2. Black (GHOST moves first)");
    println!("  3. Watch GHOST play itself (demo mode)");
    
    print!("\nChoice (1-3): ");
    io::stdout().flush().unwrap();
    
    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();
    
    let player_color = match choice.trim() {
        "1" => Some(Color::White),
        "2" => Some(Color::Black),
        "3" => None, // Demo mode
        _ => Some(Color::White),
    };
    
    let mut game = ChessGame::new();
    let mut last_move = None;
    let mut move_number = 1;
    let mut last_hint: Option<String> = None;  // Store last hint for display
    
    println!("\n\x1b[32mStarting game! Enter moves in UCI format (e.g., e2e4, e1g1 for castling)\x1b[0m");
    println!("\x1b[32mType 'quit' to exit, 'help' for commands\x1b[0m\n");
    
    // Main game loop
    loop {
        // Display board
        render_board(&game, last_move.clone());
        
        // Check game status
        match game.get_status() {
            GameStatus::Checkmate(color) => {
                let winner = if color == Color::White { "Black (GHOST)" } else { "White (You)" };
                println!("\n\x1b[32m╔════════════════════════════════╗");
                println!("║         CHECKMATE!             ║");
                println!("║     {} wins!    ║", winner);
                println!("╚════════════════════════════════╝\x1b[0m");
                break;
            }
            GameStatus::Stalemate => {
                println!("\n\x1b[33m╔════════════════════════════════╗");
                println!("║         STALEMATE!             ║");
                println!("║         Draw by rule           ║");
                println!("╚════════════════════════════════╝\x1b[0m");
                break;
            }
            GameStatus::DrawByFiftyMove => {
                println!("\n\x1b[33m╔════════════════════════════════╗");
                println!("║         DRAW!                  ║");
                println!("║    50-move rule reached        ║");
                println!("╚════════════════════════════════╝\x1b[0m");
                break;
            }
            GameStatus::Check(color) => {
                let who = if color == Color::White { "White" } else { "Black" };
                println!("\n\x1b[31m*** CHECK! {} king is under attack! ***\x1b[0m\n", who);
            }
            _ => {}
        }
        
        let current_side = if game.board.side_to_move == 1 { Color::White } else { Color::Black };
        let is_ghost_turn = player_color.map(|c| c != current_side).unwrap_or(true);
        let is_demo = player_color.is_none();
        
        if is_ghost_turn {
            // GHOST's turn - use dual-process engine if available
            let ghost_result = if let Some(ref mut engine) = dual_engine {
                // Dual-process mode: GHOST suggests, Stockfish verifies
                if let Some((mv, reason)) = engine.select_move_with_critic(&game, &manifold, current_side) {
                    let uci = format!("{}{}", mv.from.to_uci(), mv.to.to_uci());
                    Some((uci, reason))
                } else {
                    None
                }
            } else {
                // Pure GHOST mode
                ghost_thinks(&game, &manifold, current_side)
            };
            
            if let Some((uci_move, _reason)) = ghost_result {
                let from = uci_move[0..2].to_string();
                let to = uci_move[2..4].to_string();
                
                if let Err(e) = game.make_move_uci(&uci_move) {
                    println!("\x1b[31m[ERROR] GHOST made illegal move: {}\x1b[0m", e);
                    break;
                }
                
                last_move = Some((from, to));
                
                if !is_demo {
                    println!("\x1b[36m[GHOST played: {}]\x1b[0m", uci_move);
                }
                
                move_number += 1;
            } else {
                println!("\x1b[31m[GHOST resigns - no valid moves]\x1b[0m");
                break;
            }
        } else {
            // Player's turn
            let side_str = if current_side == Color::White { "White" } else { "Black" };

            // Auto-generate hint every turn
            let hint_color = if game.board.side_to_move == 1 { Color::White } else { Color::Black };
            let auto_hint = select_move_with_ghost(&game, &manifold, hint_color)
                .map(|(mv, _)| format!("{}{}", mv.from.to_uci(), mv.to.to_uci()));

            // Print prompt with hint pre-typed so player just hits Enter to accept
            if let Some(ref hint) = auto_hint {
                print!("\x1b[33m[{} to move] Enter move (Enter={}): \x1b[0m{}", side_str, hint, hint);
            } else {
                print!("\x1b[32m[{} to move] Enter move: \x1b[0m", side_str);
            }
            io::stdout().flush().unwrap();

            let mut raw_input = String::new();
            io::stdin().read_line(&mut raw_input).unwrap();
            let typed = raw_input.trim();

            // If player just hit Enter and we have a hint, use the hint
            let input = if typed.is_empty() {
                auto_hint.as_deref().unwrap_or("")
            } else {
                typed
            };

            let mut move_to_play: Option<String> = None;

            match input {
                "quit" | "exit" => { println!("\nThanks for playing!"); break; }
                "help" => {
                    println!("\nCommands:");
                    println!("  e2e4  - Make a move (UCI format)");
                    println!("  eval  - Get GHOST's evaluation");
                    println!("  moves - Show all legal moves");
                    println!("  quit  - Exit game\n");
                    continue;
                }
                "eval" => {
                    let (score, reasons) = evaluate_position_with_ghost(&game, &manifold);
                    println!("\n\x1b[36m[GHOST Evaluation]");
                    println!("  Score: {:.2} pawns", score);
                    println!("  Resonance: {}\x1b[0m\n", reasons.join(", "));
                    continue;
                }
                "moves" => {
                    let moves = game.generate_legal_moves();
                    println!("\nLegal moves ({}):", moves.len());
                    for (i, mv) in moves.iter().take(20).enumerate() {
                        print!("{}{} ", mv.from.to_uci(), mv.to.to_uci());
                        if (i + 1) % 10 == 0 { println!(); }
                    }
                    if moves.len() > 20 { println!("... and {} more", moves.len() - 20); }
                    println!();
                    continue;
                }
                mv if mv.len() >= 4 => { move_to_play = Some(mv.to_string()); }
                _ => {
                    println!("\x1b[31mInvalid move format. Use UCI (e.g., e2e4)\x1b[0m\n");
                    continue;
                }
            }

            if let Some(mv_str) = move_to_play {
                let legal_moves = game.generate_legal_moves();
                let legal_ucis: Vec<String> = legal_moves.iter()
                    .map(|m| format!("{}{}", m.from.to_uci(), m.to.to_uci()))
                    .collect();

                if !legal_ucis.contains(&mv_str) {
                    println!("\x1b[31mIllegal move: {}\x1b[0m\n", mv_str);
                    continue;
                }

                let from = mv_str[0..2].to_string();
                let to = mv_str[2..4].to_string();

                if let Err(e) = game.make_move_uci(&mv_str) {
                    println!("\x1b[31mError making move: {}\x1b[0m\n", e);
                    continue;
                }

                last_move = Some((from, to));
                last_hint = None;
                println!("\x1b[32m[You played: {}]\x1b[0m\n", mv_str);
                move_number += 1;
            }
            continue;
        }
        
        // Small delay for demo mode
        if is_demo {
            thread::sleep(Duration::from_millis(1500));
        }
    }
    
    println!("\n[SYSTEM] Game complete. Thanks for playing GHOST Chess!");
    println!("[SYSTEM] The manifold has grown through this game.");
}

// Local evaluation functions (using local module copies)
fn evaluate_position_with_ghost(game: &ChessGame, manifold: &[ChessFact]) -> (f64, Vec<String>) {
    let (re, im) = game.board.encode();
    let resonant = ChessResonance::find_resonant_positions(manifold, &re, &im, 5);
    
    let mut total_score = 0.0;
    let mut reasons = Vec::new();
    
    for (idx, score) in resonant.iter().take(3) {
        let fact = &manifold[*idx];
        total_score += fact.evaluation * score;
        
        if let Some(ref opening) = fact.opening {
            reasons.push(format!("{} (score: {:.2})", opening, score));
        }
    }
    
    let normalized_score = total_score / 100.0;
    (normalized_score, reasons)
}

/// Parse side to move from FEN string
fn side_from_fen(fen: &str) -> Option<Color> {
    let parts: Vec<&str> = fen.split_whitespace().collect();
    if parts.len() >= 2 {
        match parts[1] {
            "w" => Some(Color::White),
            "b" => Some(Color::Black),
            _ => None,
        }
    } else {
        None
    }
}

fn select_move_with_ghost(game: &ChessGame, manifold: &[ChessFact], ghost_color: Color) -> Option<(chess_game::Move, String)> {
    use std::collections::HashMap;
    use rand::seq::SliceRandom;
    
    let legal_moves = game.generate_legal_moves();
    
    if legal_moves.is_empty() {
        return None;
    }
    
    // Filter legal moves to only those for GHOST's color
    let ghost_legal_moves: Vec<_> = legal_moves.into_iter()
        .filter(|mv| {
            match game.board.pieces[mv.from.0 as usize] {
                piece if piece > 0 && ghost_color == Color::White => true,
                piece if piece < 0 && ghost_color == Color::Black => true,
                _ => false,
            }
        })
        .collect();
    
    if ghost_legal_moves.is_empty() {
        return None;
    }
    
    // Get current position encoding
    let (re, im) = game.board.encode();
    
    // Find resonant positions from manifold
    let resonant = ChessResonance::find_resonant_positions(manifold, &re, &im, 10);
    
    // Pre-build legal move lookup: destination square -> list of legal moves
    // This lets us match algebraic moves like "e4" (dest only) or "Nf3" (piece+dest)
    // against actual legal moves without a full algebraic parser.
    let mut move_suggestions: HashMap<String, (f64, String)> = HashMap::new();
    
    // Also build a set of legal UCIs for direct matching
    let legal_uci_set: Vec<String> = ghost_legal_moves.iter()
        .map(|m| format!("{}{}", m.from.to_uci(), m.to.to_uci()))
        .collect();
    
    for (idx, resonance) in resonant {
        let fact = &manifold[idx];
        
        let uci_move = &fact.best_move;
        if uci_move.is_empty() { continue; }
        
        // Strip annotations
        let clean_move: String = uci_move.chars()
            .take_while(|c| c.is_ascii_alphabetic() || c.is_ascii_digit())
            .collect();
        
        if clean_move.is_empty() { continue; }
        
        let score = resonance * fact.stability * (1.0 + fact.evaluation.abs() / 1000.0);
        let opening = fact.opening.clone().unwrap_or_else(|| "positional".to_string());
        
        // Try direct UCI match first (e.g. "e2e4")
        if clean_move.len() == 4 && legal_uci_set.contains(&clean_move) {
            move_suggestions.entry(clean_move)
                .and_modify(|(s, r)| { if score > *s { *s = score; *r = opening.clone(); } })
                .or_insert((score, opening));
            continue;
        }
        
        // Algebraic: extract destination square (last 2 chars that are file+rank)
        // e.g. "e4" -> dest "e4", "Nf3" -> dest "f3", "Bc5" -> dest "c5", "c3" -> dest "c3"
        let chars: Vec<char> = clean_move.chars().collect();
        let dest: Option<String> = if chars.len() >= 2 {
            let last2: String = chars[chars.len()-2..].iter().collect();
            let file = last2.chars().next().unwrap();
            let rank = last2.chars().nth(1).unwrap();
            if file >= 'a' && file <= 'h' && rank >= '1' && rank <= '8' {
                Some(last2)
            } else { None }
        } else { None };
        
        if let Some(dest_sq) = dest {
            // Find all legal moves to this destination square
            for uci in &legal_uci_set {
                if uci.len() >= 4 && &uci[2..4] == dest_sq.as_str() {
                    move_suggestions.entry(uci.clone())
                        .and_modify(|(s, r)| { if score > *s { *s = score; *r = opening.clone(); } })
                        .or_insert((score, opening.clone()));
                }
            }
        }
    }
    
    // Match legal moves with manifold suggestions
    let mut best_move = None;
    let mut best_score = f64::MIN;
    let mut best_reason = String::new();
    
    for mv in &ghost_legal_moves {
        let uci = format!("{}{}", mv.from.to_uci(), mv.to.to_uci());
        if let Some((score, opening)) = move_suggestions.get(&uci) {
            if *score > best_score {
                best_score = *score;
                best_move = Some(mv.clone());
                best_reason = format!("{} (resonance: {:.2})", opening, score);
            }
        }
    }
    
    // If no manifold match, fall back to random selection
    if best_move.is_none() {
        let mut rng = rand::thread_rng();
        if let Some(mv) = ghost_legal_moves.choose(&mut rng) {
            best_move = Some(mv.clone());
            best_reason = "novel position - exploring".to_string();
        }
    }
    
    best_move.map(|mv| (mv, best_reason))
}
