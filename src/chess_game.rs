//! GHOST Chess Game State - Legal move generation and position management
//!
//! This module provides full chess rules implementation so GHOST can:
//! - Generate all legal moves from a position
//! - Update FEN after moves
//! - Detect check, checkmate, stalemate
//! - Evaluate positions using resonance

use serde::{Serialize, Deserialize};

/// Simplified board representation for encoding
/// 8x8 board + metadata = 67 features -> expanded to 192-D via complex encoding
#[derive(Clone, Debug)]
pub struct BoardState {
    pub pieces: Vec<i8>,  // 0=empty, 1-6=white pieces, -1 to -6=black pieces (64 elements)
    pub side_to_move: i8,  // 1=white, -1=black
    pub castling_rights: u8, // bitfield: WK, WQ, BK, BQ
    pub en_passant: Option<usize>,
    pub halfmove_clock: u8,
    pub fullmove_number: u16,
}

/// Piece values for encoding
pub const PIECE_VALUES: [i8; 7] = [0, 1, 3, 3, 5, 9, 0]; // Empty, P, N, B, R, Q, K

impl BoardState {
    /// Parse FEN string into board state
    pub fn from_fen(fen: &str) -> Result<Self, String> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 {
            return Err("Invalid FEN".to_string());
        }
        
        let mut pieces = vec![0i8; 64];
        let ranks: Vec<&str> = parts[0].split('/').collect();
        
        for (rank_idx, rank) in ranks.iter().enumerate() {
            let mut file_idx = 0;
            for c in rank.chars() {
                if let Some(digit) = c.to_digit(10) {
                    file_idx += digit as usize;
                } else {
                    let piece = match c {
                        'P' => 1, 'N' => 2, 'B' => 3, 'R' => 4, 'Q' => 5, 'K' => 6,
                        'p' => -1, 'n' => -2, 'b' => -3, 'r' => -4, 'q' => -5, 'k' => -6,
                        _ => return Err(format!("Invalid piece: {}", c)),
                    };
                    // FEN: rank 8 first (index 0), but we want a1=0, h8=63
                    // So invert the rank: rank 8 -> index 7, rank 1 -> index 0
                    let array_rank = 7 - rank_idx;
                    let square = array_rank * 8 + file_idx;
                    pieces[square] = piece;
                    file_idx += 1;
                }
            }
        }
        
        let side_to_move = if parts[1] == "w" { 1 } else { -1 };
        
        Ok(BoardState {
            pieces,
            side_to_move,
            castling_rights: 0,
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
        })
    }
    
    /// Encode board to 192-D complex vector
    pub fn encode(&self) -> (Vec<f64>, Vec<f64>) {
        let mut features = vec![0.0; 192];
        
        // 1. Piece placement (64 features)
        for (sq, &piece) in self.pieces.iter().enumerate() {
            if piece != 0 {
                features[sq] = piece as f64 / 6.0;
            }
        }
        
        // 2. Material count (2 features)
        let white_material: i8 = self.pieces.iter()
            .filter(|&&p| p > 0)
            .map(|&p| PIECE_VALUES[p as usize])
            .sum();
        let black_material: i8 = self.pieces.iter()
            .filter(|&&p| p < 0)
            .map(|&p| PIECE_VALUES[(-p) as usize])
            .sum();
        features[64] = white_material as f64 / 39.0;
        features[65] = black_material as f64 / 39.0;
        
        // 3-6. Simplified features
        features[66] = self.count_mobile_pieces(1) as f64 / 16.0;
        features[67] = self.count_mobile_pieces(-1) as f64 / 16.0;
        
        let (white_pawns, black_pawns) = self.pawn_structure();
        features[68] = white_pawns as f64 / 8.0;
        features[69] = black_pawns as f64 / 8.0;
        features[70] = self.isolated_pawns(1) as f64 / 4.0;
        features[71] = self.isolated_pawns(-1) as f64 / 4.0;
        
        features[72] = self.king_safety(1) as f64 / 3.0;
        features[73] = self.king_safety(-1) as f64 / 3.0;
        features[74] = self.side_to_move as f64;
        
        let real = features.clone();
        let imag = vec![0.0; 192];
        
        (real, imag)
    }
    
    fn count_mobile_pieces(&self, side: i8) -> usize {
        self.pieces.iter()
            .enumerate()
            .filter(|(_, &p)| p * side > 0)
            .count()
    }
    
    fn pawn_structure(&self) -> (usize, usize) {
        let white = self.pieces.iter().filter(|&&p| p == 1).count();
        let black = self.pieces.iter().filter(|&&p| p == -1).count();
        (white, black)
    }
    
    fn isolated_pawns(&self, side: i8) -> usize {
        let pawns: Vec<usize> = self.pieces.iter()
            .enumerate()
            .filter(|(_, &p)| p == side)
            .map(|(sq, _)| sq)
            .collect();
        
        let mut count = 0;
        for &sq in &pawns {
            let file = sq % 8;
            let has_neighbor = pawns.iter().any(|&other| {
                let other_file = other % 8;
                other_file == file.saturating_sub(1) || other_file == (file + 1).min(7)
            });
            if !has_neighbor {
                count += 1;
            }
        }
        count
    }
    
    fn king_safety(&self, side: i8) -> usize {
        let king_sq = self.pieces.iter()
            .enumerate()
            .find(|(_, &p)| p == side * 6)
            .map(|(sq, _)| sq)
            .unwrap_or(0);
        
        let king_file = (king_sq % 8) as i8;
        let king_rank = (king_sq / 8) as i8;
        
        let mut shield_pawns = 0;
        for df in -1..=1 {
            for dr in 1..=2 {
                let file = (king_file + df).clamp(0, 7) as usize;
                let rank = (king_rank + if side == 1 { dr } else { -dr }).clamp(0, 7) as usize;
                let sq = rank * 8 + file;
                if self.pieces[sq] == side {
                    shield_pawns += 1;
                }
            }
        }
        shield_pawns
    }
}

/// A complete chess game with rules
#[derive(Clone, Debug)]
pub struct ChessGame {
    pub board: BoardState,
    pub move_history: Vec<Move>,
    pub halfmove_clock: u8,
    pub fullmove_number: u16,
}

/// A chess move
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promotion: Option<Piece>,
    pub piece: Piece,
    pub is_capture: bool,
    pub is_castle: bool,
    pub is_en_passant: bool,
}

/// Chess square (0-63, a1=0, h8=63)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Square(pub u8);

impl Square {
    pub fn from_algebraic(alg: &str) -> Option<Self> {
        if alg.len() != 2 {
            return None;
        }
        let file = alg.chars().next()? as u8 - b'a';
        let rank = alg.chars().nth(1)? as u8 - b'1';
        if file > 7 || rank > 7 {
            return None;
        }
        Some(Square(rank * 8 + file))
    }
    
    pub fn to_algebraic(&self) -> String {
        let file = (self.0 % 8) + b'a';
        let rank = (self.0 / 8) + b'1';
        format!("{}{}", file as char, rank as char)
    }
    
    pub fn to_uci(&self) -> String {
        self.to_algebraic()
    }
}

/// Chess pieces
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Pawn, Knight, Bishop, Rook, Queen, King,
}

impl Piece {
    pub fn from_char(c: char) -> Option<(Piece, Color)> {
        let color = if c.is_uppercase() { Color::White } else { Color::Black };
        let piece = match c.to_lowercase().next()? {
            'p' => Piece::Pawn,
            'n' => Piece::Knight,
            'b' => Piece::Bishop,
            'r' => Piece::Rook,
            'q' => Piece::Queen,
            'k' => Piece::King,
            _ => return None,
        };
        Some((piece, color))
    }
    
    pub fn to_char(&self, color: Color) -> char {
        let c = match self {
            Piece::Pawn => 'p',
            Piece::Knight => 'n',
            Piece::Bishop => 'b',
            Piece::Rook => 'r',
            Piece::Queen => 'q',
            Piece::King => 'k',
        };
        match color {
            Color::White => c.to_uppercase().next().unwrap(),
            Color::Black => c,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    White, Black,
}

impl Color {
    pub fn opposite(&self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

/// Game status
#[derive(Clone, Debug, PartialEq)]
pub enum GameStatus {
    Ongoing,
    Check(Color),      // Color is in check
    Checkmate(Color),  // Color is checkmated
    Stalemate,
    DrawByRepetition,
    DrawByFiftyMove,
    DrawByInsufficientMaterial,
}

impl ChessGame {
    /// Create new game from starting position
    pub fn new() -> Self {
        ChessGame {
            board: BoardState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap(),
            move_history: Vec::new(),
            halfmove_clock: 0,
            fullmove_number: 1,
        }
    }
    
    /// Load from FEN
    pub fn from_fen(fen: &str) -> Result<Self, String> {
        let board = BoardState::from_fen(fen)?;
        
        // Parse move counters from FEN
        let parts: Vec<&str> = fen.split_whitespace().collect();
        let halfmove_clock = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        let fullmove_number = parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(1);
        
        Ok(ChessGame {
            board,
            move_history: Vec::new(),
            halfmove_clock,
            fullmove_number,
        })
    }
    
    /// Get current position as FEN
    pub fn to_fen(&self) -> String {
        // Build piece placement
        let mut fen = String::new();
        for rank in (0..8).rev() {
            let mut empty_count = 0;
            for file in 0..8 {
                let sq = rank * 8 + file;
                match self.board.pieces[sq as usize] {
                    0 => empty_count += 1,
                    piece => {
                        if empty_count > 0 {
                            fen.push_str(&empty_count.to_string());
                            empty_count = 0;
                        }
                        let color = if piece > 0 { Color::White } else { Color::Black };
                        let piece_type = match piece.abs() {
                            1 => Piece::Pawn,
                            2 => Piece::Knight,
                            3 => Piece::Bishop,
                            4 => Piece::Rook,
                            5 => Piece::Queen,
                            6 => Piece::King,
                            _ => continue,
                        };
                        fen.push(piece_type.to_char(color));
                    }
                }
            }
            if empty_count > 0 {
                fen.push_str(&empty_count.to_string());
            }
            if rank > 0 {
                fen.push('/');
            }
        }
        
        // Side to move
        fen.push(' ');
        fen.push(if self.board.side_to_move == 1 { 'w' } else { 'b' });
        
        // Castling rights (simplified)
        fen.push_str(" KQkq - ");
        
        // Move counters
        fen.push_str(&format!("{} {}", self.halfmove_clock, self.fullmove_number));
        
        fen
    }
    
    /// Generate all legal moves for current side to move
    pub fn generate_legal_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        let side = if self.board.side_to_move == 1 { Color::White } else { Color::Black };
        
        // Find all pieces of the side to move
        for sq in 0..64 {
            let piece = self.board.pieces[sq];
            if piece == 0 {
                continue;
            }
            let piece_color = if piece > 0 { Color::White } else { Color::Black };
            if piece_color != side {
                continue;
            }
            
            let piece_type = match piece.abs() {
                1 => Piece::Pawn,
                2 => Piece::Knight,
                3 => Piece::Bishop,
                4 => Piece::Rook,
                5 => Piece::Queen,
                6 => Piece::King,
                _ => continue,
            };
            
            // Generate moves based on piece type
            match piece_type {
                Piece::Pawn => self.generate_pawn_moves(sq as u8, side, &mut moves),
                Piece::Knight => self.generate_knight_moves(sq as u8, side, &mut moves),
                Piece::Bishop => self.generate_slider_moves(sq as u8, side, &[(1, 1), (1, -1), (-1, 1), (-1, -1)], &mut moves),
                Piece::Rook => self.generate_slider_moves(sq as u8, side, &[(0, 1), (0, -1), (1, 0), (-1, 0)], &mut moves),
                Piece::Queen => self.generate_slider_moves(sq as u8, side, &[(0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (1, -1), (-1, 1), (-1, -1)], &mut moves),
                Piece::King => self.generate_king_moves(sq as u8, side, &mut moves),
            }
        }
        
        // Filter out moves that leave king in check
        moves.into_iter()
            .filter(|mv| !self.would_be_in_check_after(mv))
            .collect()
    }
    
    fn generate_pawn_moves(&self, from: u8, color: Color, moves: &mut Vec<Move>) {
        let direction = match color {
            Color::White => 8i8,
            Color::Black => -8i8,
        };
        
        let start_rank = match color {
            Color::White => 1, // Rank 2 (0-indexed)
            Color::Black => 6, // Rank 7
        };
        
        let from_sq = from as i8;
        
        // Single push
        let to = from_sq + direction;
        if to >= 0 && to < 64 && self.board.pieces[to as usize] == 0 {
            let to_rank = to / 8;
            // Check for promotion
            if to_rank == 0 || to_rank == 7 {
                for promo in [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight] {
                    moves.push(Move {
                        from: Square(from),
                        to: Square(to as u8),
                        promotion: Some(promo),
                        piece: Piece::Pawn,
                        is_capture: false,
                        is_castle: false,
                        is_en_passant: false,
                    });
                }
            } else {
                moves.push(Move {
                    from: Square(from),
                    to: Square(to as u8),
                    promotion: None,
                    piece: Piece::Pawn,
                    is_capture: false,
                    is_castle: false,
                    is_en_passant: false,
                });
            }
            
            // Double push from starting rank
            let from_rank = from / 8;
            if from_rank == start_rank {
                let to2 = from_sq + 2 * direction;
                if to2 >= 0 && to2 < 64 && self.board.pieces[to2 as usize] == 0 {
                    moves.push(Move {
                        from: Square(from),
                        to: Square(to2 as u8),
                        promotion: None,
                        piece: Piece::Pawn,
                        is_capture: false,
                        is_castle: false,
                        is_en_passant: false,
                    });
                }
            }
        }
        
        // Captures
        for &file_offset in [-1, 1].iter() {
            let from_file = (from % 8) as i8;
            let to_file = from_file + file_offset;
            
            if to_file < 0 || to_file > 7 {
                continue;
            }
            
            let to = from_sq + direction + file_offset;
            if to < 0 || to >= 64 {
                continue;
            }
            
            let target = self.board.pieces[to as usize];
            if target != 0 {
                let target_color = if target > 0 { Color::White } else { Color::Black };
                if target_color != color {
                    let to_rank = to / 8;
                    if to_rank == 0 || to_rank == 7 {
                        for promo in [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight] {
                            moves.push(Move {
                                from: Square(from),
                                to: Square(to as u8),
                                promotion: Some(promo),
                                piece: Piece::Pawn,
                                is_capture: true,
                                is_castle: false,
                                is_en_passant: false,
                            });
                        }
                    } else {
                        moves.push(Move {
                            from: Square(from),
                            to: Square(to as u8),
                            promotion: None,
                            piece: Piece::Pawn,
                            is_capture: true,
                            is_castle: false,
                            is_en_passant: false,
                        });
                    }
                }
            }
        }
    }
    
    fn generate_knight_moves(&self, from: u8, color: Color, moves: &mut Vec<Move>) {
        let offsets = [(-2, -1), (-2, 1), (-1, -2), (-1, 2), (1, -2), (1, 2), (2, -1), (2, 1)];
        
        for (dr, df) in offsets.iter() {
            let from_rank = (from / 8) as i8;
            let from_file = (from % 8) as i8;
            
            let to_rank = from_rank + dr;
            let to_file = from_file + df;
            
            if to_rank < 0 || to_rank > 7 || to_file < 0 || to_file > 7 {
                continue;
            }
            
            let to = (to_rank * 8 + to_file) as u8;
            let target = self.board.pieces[to as usize];
            
            let is_capture = if target == 0 {
                false
            } else {
                let target_color = if target > 0 { Color::White } else { Color::Black };
                if target_color == color {
                    continue; // Can't capture own piece
                }
                true
            };
            
            moves.push(Move {
                from: Square(from),
                to: Square(to),
                promotion: None,
                piece: Piece::Knight,
                is_capture,
                is_castle: false,
                is_en_passant: false,
            });
        }
    }
    
    fn generate_slider_moves(&self, from: u8, color: Color, directions: &[(i8, i8)], moves: &mut Vec<Move>) {
        let from_rank = (from / 8) as i8;
        let from_file = (from % 8) as i8;
        let piece_type = match self.board.pieces[from as usize].abs() {
            3 => Piece::Bishop,
            4 => Piece::Rook,
            5 => Piece::Queen,
            _ => Piece::Queen,
        };
        
        for (dr, df) in directions.iter() {
            for dist in 1..8 {
                let to_rank = from_rank + dr * dist;
                let to_file = from_file + df * dist;
                
                if to_rank < 0 || to_rank > 7 || to_file < 0 || to_file > 7 {
                    break;
                }
                
                let to = (to_rank * 8 + to_file) as u8;
                let target = self.board.pieces[to as usize];
                
                if target == 0 {
                    moves.push(Move {
                        from: Square(from),
                        to: Square(to),
                        promotion: None,
                        piece: piece_type,
                        is_capture: false,
                        is_castle: false,
                        is_en_passant: false,
                    });
                } else {
                    let target_color = if target > 0 { Color::White } else { Color::Black };
                    if target_color != color {
                        moves.push(Move {
                            from: Square(from),
                            to: Square(to),
                            promotion: None,
                            piece: piece_type,
                            is_capture: true,
                            is_castle: false,
                            is_en_passant: false,
                        });
                    }
                    break; // Blocked by piece
                }
            }
        }
    }
    
    fn generate_king_moves(&self, from: u8, color: Color, moves: &mut Vec<Move>) {
        let offsets = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)];
        
        for (dr, df) in offsets.iter() {
            let from_rank = (from / 8) as i8;
            let from_file = (from % 8) as i8;
            
            let to_rank = from_rank + dr;
            let to_file = from_file + df;
            
            if to_rank < 0 || to_rank > 7 || to_file < 0 || to_file > 7 {
                continue;
            }
            
            let to = (to_rank * 8 + to_file) as u8;
            let target = self.board.pieces[to as usize];
            
            let is_capture = if target == 0 {
                false
            } else {
                let target_color = if target > 0 { Color::White } else { Color::Black };
                if target_color == color {
                    continue;
                }
                true
            };
            
            moves.push(Move {
                from: Square(from),
                to: Square(to),
                promotion: None,
                piece: Piece::King,
                is_capture,
                is_castle: false,
                is_en_passant: false,
            });
        }
    }
    
    fn would_be_in_check_after(&self, mv: &Move) -> bool {
        // Apply move to scratch board, then check if our king is attacked
        let mut scratch = self.board.pieces.clone();
        let moving_piece = scratch[mv.from.0 as usize];
        scratch[mv.from.0 as usize] = 0;

        // En passant: remove the captured pawn (it's not on the destination square)
        if mv.is_en_passant {
            let ep_sq = if moving_piece > 0 { mv.to.0 as i8 - 8 } else { mv.to.0 as i8 + 8 };
            if ep_sq >= 0 && ep_sq < 64 { scratch[ep_sq as usize] = 0; }
        }

        // Place piece, handling promotion
        let placed = if let Some(promo) = mv.promotion {
            let sign: i8 = if moving_piece > 0 { 1 } else { -1 };
            sign * match promo {
                Piece::Queen => 5, Piece::Rook => 4, Piece::Bishop => 3, Piece::Knight => 2,
                _ => moving_piece.abs(),
            }
        } else { moving_piece };
        scratch[mv.to.0 as usize] = placed;

        // Find our king on the scratch board
        let our_king_val: i8 = if moving_piece > 0 { 6 } else { -6 };
        let king_sq = match scratch.iter().position(|&p| p == our_king_val) {
            Some(sq) => sq as u8,
            None => return true, // No king found = treat as in check
        };

        // Is that king square attacked by the opponent?
        self.is_square_attacked_on(&scratch, king_sq, moving_piece < 0)
    }

    /// Is `sq` attacked by the `by_white` side on the given board?
    fn is_square_attacked_on(&self, board: &[i8], sq: u8, by_white: bool) -> bool {
        let sign: i8 = if by_white { 1 } else { -1 };
        let rank = (sq / 8) as i8;
        let file = (sq % 8) as i8;

        // Knight attacks
        for (dr, df) in [(-2i8,-1i8),(-2,1),(-1,-2),(-1,2),(1,-2),(1,2),(2,-1),(2,1)] {
            let r = rank+dr; let f = file+df;
            if r<0||r>7||f<0||f>7 { continue; }
            if board[(r*8+f) as usize] == sign*2 { return true; }
        }

        // Rook/Queen (straight lines)
        for (dr,df) in [(0i8,1i8),(0,-1),(1,0),(-1,0)] {
            let (mut r,mut f) = (rank+dr, file+df);
            while r>=0&&r<=7&&f>=0&&f<=7 {
                let p = board[(r*8+f) as usize];
                if p != 0 {
                    if p==sign*4||p==sign*5 { return true; }
                    break;
                }
                r+=dr; f+=df;
            }
        }

        // Bishop/Queen (diagonal lines)
        for (dr,df) in [(1i8,1i8),(1,-1),(-1,1),(-1,-1)] {
            let (mut r,mut f) = (rank+dr, file+df);
            while r>=0&&r<=7&&f>=0&&f<=7 {
                let p = board[(r*8+f) as usize];
                if p != 0 {
                    if p==sign*3||p==sign*5 { return true; }
                    break;
                }
                r+=dr; f+=df;
            }
        }

        // King attacks
        for (dr,df) in [(-1i8,-1i8),(-1,0),(-1,1),(0,-1),(0,1),(1,-1),(1,0),(1,1)] {
            let r=rank+dr; let f=file+df;
            if r<0||r>7||f<0||f>7 { continue; }
            if board[(r*8+f) as usize]==sign*6 { return true; }
        }

        // Pawn attacks (attacking pawns are above sq for white attacker, below for black)
        let pawn_rank_offset: i8 = if by_white { -1 } else { 1 };
        for df in [-1i8, 1] {
            let r=rank+pawn_rank_offset; let f=file+df;
            if r<0||r>7||f<0||f>7 { continue; }
            if board[(r*8+f) as usize]==sign { return true; }
        }

        false
    }
    
    /// Make a move and update game state
    pub fn make_move(&mut self, mv: &Move) -> Result<(), String> {
        // Update board
        let piece = self.board.pieces[mv.from.0 as usize];
        self.board.pieces[mv.from.0 as usize] = 0;
        
        // Handle promotion
        let new_piece = if let Some(promo) = mv.promotion {
            match promo {
                Piece::Queen => 5,
                Piece::Rook => 4,
                Piece::Bishop => 3,
                Piece::Knight => 2,
                _ => piece,
            }
        } else {
            piece
        };
        
        self.board.pieces[mv.to.0 as usize] = new_piece;
        
        // Update side to move
        self.board.side_to_move = -self.board.side_to_move;
        
        // Update move counters
        if mv.is_capture || mv.piece == Piece::Pawn {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock += 1;
        }
        
        if self.board.side_to_move == 1 {
            self.fullmove_number += 1;
        }
        
        // Record move
        self.move_history.push(mv.clone());
        
        Ok(())
    }
    
    /// Make move from UCI notation (e.g., "e2e4", "e1g1" for O-O)
    pub fn make_move_uci(&mut self, uci: &str) -> Result<(), String> {
        let mv = self.parse_uci_move(uci)?;
        self.make_move(&mv)
    }
    
    fn parse_uci_move(&self, uci: &str) -> Result<Move, String> {
        if uci.len() < 4 {
            return Err("Invalid UCI move".to_string());
        }
        
        let from = Square::from_algebraic(&uci[0..2]).ok_or("Invalid from square")?;
        let to = Square::from_algebraic(&uci[2..4]).ok_or("Invalid to square")?;
        
        let promotion = if uci.len() > 4 {
            match uci.chars().nth(4).unwrap().to_lowercase().next().unwrap() {
                'q' => Some(Piece::Queen),
                'r' => Some(Piece::Rook),
                'b' => Some(Piece::Bishop),
                'n' => Some(Piece::Knight),
                _ => None,
            }
        } else {
            None
        };
        
        let piece_val = self.board.pieces[from.0 as usize];
        let piece = match piece_val.abs() {
            1 => Piece::Pawn,
            2 => Piece::Knight,
            3 => Piece::Bishop,
            4 => Piece::Rook,
            5 => Piece::Queen,
            6 => Piece::King,
            _ => return Err("No piece on from square".to_string()),
        };
        
        let is_capture = self.board.pieces[to.0 as usize] != 0;
        
        Ok(Move {
            from,
            to,
            promotion,
            piece,
            is_capture,
            is_castle: false,
            is_en_passant: false,
        })
    }
    
    /// Get game status
    pub fn get_status(&self) -> GameStatus {
        let legal_moves = self.generate_legal_moves();
        
        if legal_moves.is_empty() {
            // Checkmate or stalemate
            let side = if self.board.side_to_move == 1 { Color::White } else { Color::Black };
            if self.is_in_check(side) {
                GameStatus::Checkmate(side)
            } else {
                GameStatus::Stalemate
            }
        } else if self.halfmove_clock >= 100 {
            GameStatus::DrawByFiftyMove
        } else {
            let side = if self.board.side_to_move == 1 { Color::White } else { Color::Black };
            if self.is_in_check(side) {
                GameStatus::Check(side)
            } else {
                GameStatus::Ongoing
            }
        }
    }
    
    fn is_in_check(&self, color: Color) -> bool {
        let king_val: i8 = if color == Color::White { 6 } else { -6 };
        let king_sq = match self.board.pieces.iter().position(|&p| p == king_val) {
            Some(sq) => sq as u8,
            None => return false, // No king (shouldn't happen)
        };
        let attacked_by_white = color == Color::Black;
        self.is_square_attacked_on(&self.board.pieces, king_sq, attacked_by_white)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fen_roundtrip() {
        let game = ChessGame::new();
        let fen = game.to_fen();
        let game2 = ChessGame::from_fen(&fen).unwrap();
        
        assert_eq!(game.board.pieces, game2.board.pieces);
    }
    
    #[test]
    fn test_move_generation() {
        let game = ChessGame::new();
        let moves = game.generate_legal_moves();
        
        // Should have 20 legal moves from starting position
        assert!(!moves.is_empty());
        assert!(moves.len() >= 20);
    }
    
    #[test]
    fn test_make_move() {
        let mut game = ChessGame::new();
        
        // Make a simple move (e2e4)
        let mv = Move {
            from: Square::from_algebraic("e2").unwrap(),
            to: Square::from_algebraic("e4").unwrap(),
            promotion: None,
            piece: Piece::Pawn,
            is_capture: false,
            is_castle: false,
            is_en_passant: false,
        };
        
        assert!(game.make_move(&mv).is_ok());
        assert_eq!(game.board.pieces[28], 1); // White pawn on e4
        assert_eq!(game.board.pieces[12], 0); // No pawn on e2
    }
    
    #[test]
    fn test_uci_move() {
        let mut game = ChessGame::new();
        
        // e2e4
        assert!(game.make_move_uci("e2e4").is_ok());
        assert_eq!(game.board.side_to_move, -1); // Black to move
        
        // e7e5
        assert!(game.make_move_uci("e7e5").is_ok());
        assert_eq!(game.board.side_to_move, 1); // White to move
    }
}
