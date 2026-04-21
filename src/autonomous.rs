//! autonomous.rs — Ghost Resonance Autonomous Consciousness Engine
//!
//! This process runs independently of the main ghost binary.
//! It continuously cycles through perception, dreaming, reflection,
//! and consolidation — mimicking the background processing of a brain
//! that is always thinking even when not being spoken to.
//!
//! Place in src/autonomous.rs, add to Cargo.toml:
//!   [[bin]]
//!   name = "autonomous"
//!   path = "src/autonomous.rs"
//!
//! Run alongside ghost.exe:
//!   .\target\release\autonomous.exe
//!   .\target\release\ghost.exe   (in another terminal)
//!
//! Both share manifold.json as their common memory.

use num_complex::Complex64;
use ndarray::{Array1, Array2};

use std::fs::File;
use std::io::{self, Write};

use std::time::{Duration, Instant};
use serde::{Serialize, Deserialize};
use ort::session::Session;
use ort::value::Tensor;
use ort::inputs;
use tokenizers::Tokenizer;
use std::sync::{Mutex, OnceLock};
use rand::seq::SliceRandom;
use rand::Rng;

pub const MANIFOLD_DIM: usize = 192;

// ── Shared types (must match main.rs) ────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Fact {
    question:  String,
    answer:    String,
    vector_re: Vec<f64>,
    vector_im: Vec<f64>,
    #[serde(default = "default_stability")]
    stability: f64,
    #[serde(default)]
    is_dream:  bool,
}
fn default_stability() -> f64 { 1.0 }

// ── Thought log entry — the Ghost's stream of consciousness ──────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Thought {
    timestamp:    u64,        // unix seconds
    thought_type: String,     // "dream", "reflection", "question", "synthesis", "consolidation"
    content:      String,
    resonance:    f64,
    cycle:        u64,
}

#[derive(Serialize, Deserialize, Default)]
struct ConsciousnessLog {
    thoughts: Vec<Thought>,
    cycle:    u64,
    awakened: u64,  // unix timestamp of first run
}

// ── ONNX encoder (identical to main.rs) ──────────────────────────────────────

struct Encoder { session: Mutex<Session>, tokenizer: Tokenizer }
static ENCODER: OnceLock<Encoder> = OnceLock::new();

fn get_encoder() -> &'static Encoder {
    ENCODER.get_or_init(|| {
        let model_path = std::env::var("GHOST_MODEL_PATH")
            .unwrap_or_else(|_| "model/model.onnx".to_string());
        let tok_path = std::env::var("GHOST_TOKENIZER_PATH")
            .unwrap_or_else(|_| "model/tokenizer.json".to_string());
        let session = Session::builder().unwrap()
            .commit_from_file(&model_path)
            .expect("Cannot load model.");
        let tokenizer = Tokenizer::from_file(&tok_path)
            .expect("Cannot load tokenizer.");
        Encoder { session: Mutex::new(session), tokenizer }
    })
}

fn mean_pool(data: &[f32], mask: &[i64], seq_len: usize, hidden: usize) -> Vec<f32> {
    let mut pooled = vec![0_f32; hidden];
    let mut count  = 0_f32;
    for t in 0..seq_len {
        if mask[t] == 0 { continue; }
        for h in 0..hidden { pooled[h] += data[t * hidden + h]; }
        count += 1.0;
    }
    if count > 0.0 { pooled.iter_mut().for_each(|v| *v /= count); }
    let norm: f32 = pooled.iter().map(|v| v * v).sum::<f32>().sqrt();
    if norm > 0.0 { pooled.iter_mut().for_each(|v| *v /= norm); }
    pooled
}

fn encode_text(text: &str) -> Array1<Complex64> {
    let enc = get_encoder();
    let encoding = enc.tokenizer.encode(text, true).expect("Tokenise failed");
    let ids:      Vec<i64> = encoding.get_ids().iter().map(|&x| x as i64).collect();
    let mask:     Vec<i64> = encoding.get_attention_mask().iter().map(|&x| x as i64).collect();
    let type_ids: Vec<i64> = encoding.get_type_ids().iter().map(|&x| x as i64).collect();
    let seq_len = ids.len();
    let ids_t  = Tensor::from_array(Array2::from_shape_vec((1,seq_len), ids).unwrap()).unwrap();
    let mask_t = Tensor::from_array(Array2::from_shape_vec((1,seq_len), mask.clone()).unwrap()).unwrap();
    let tid_t  = Tensor::from_array(Array2::from_shape_vec((1,seq_len), type_ids).unwrap()).unwrap();
    let vec_data: Vec<f32> = {
        let mut s = enc.session.lock().unwrap();
        let out = s.run(inputs![ids_t, mask_t, tid_t]).unwrap();
        let (_shape, data) = out[0].try_extract_tensor::<f32>().unwrap();
        data.iter().copied().collect()
    };
    let emb = mean_pool(&vec_data, &mask, seq_len, 384);
    let mut vec: Array1<Complex64> = Array1::zeros(MANIFOLD_DIM);
    for i in 0..MANIFOLD_DIM {
        vec[i] = Complex64::new(emb[2*i] as f64, emb[2*i+1] as f64);
    }
    vec
}

// ── Manifold I/O ──────────────────────────────────────────────────────────────

fn load_manifold(path: &str) -> Vec<Fact> {
    use std::io::Read;
    
    let metadata = std::fs::metadata(path);
    let file_size_mb = metadata.as_ref().map(|m| m.len() / 1_048_576).unwrap_or(0);
    
    // Progress messages suppressed for cleaner autonomous output
    // if file_size_mb > 100 {
    //     println!("[AUTONOMOUS] Large manifold detected ({} MB), loading with progress...", file_size_mb);
    // }
    
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };
    
    // For very large files, read in chunks with progress
    if file_size_mb > 50 {
        let mut buffer = Vec::with_capacity(file_size_mb as usize * 1_048_576);
        let mut temp_buf = [0u8; 8192];
        let mut read_mb = 0;
        
        loop {
            match file.read(&mut temp_buf) {
                Ok(0) => break,
                Ok(n) => {
                    buffer.extend_from_slice(&temp_buf[..n]);
                    // Progress bar suppressed for cleaner autonomous output
                    // let new_mb = buffer.len() / 1_048_576;
                    // if new_mb > read_mb {
                    //     read_mb = new_mb;
                    //     print!("\r[AUTONOMOUS] Reading: {} / {} MB", read_mb, file_size_mb);
                    //     std::io::stdout().flush().unwrap();
                    // }
                }
                Err(e) => {
                    eprintln!("\n[WARN] Read error: {}", e);
                    break;
                }
            }
        }
        // println!(); // newline after progress suppressed
        
        // Parse the loaded buffer
        println!("[AUTONOMOUS] Loading manifold ({} MB)...", file_size_mb);
        match serde_json::from_slice::<Vec<Fact>>(&buffer) {
            Ok(facts) => {
                println!("[AUTONOMOUS] Loaded {} facts", facts.len());
                facts
            }
            Err(e) => {
                eprintln!("[ERROR] Parse error: {}", e);
                Vec::new()
            }
        }
    } else {
        // Small file - normal load
        serde_json::from_reader(file).unwrap_or_default()
    }
}

fn save_manifold(path: &str, kb: &[Fact]) {
    use std::io::Write;
    
    if kb.is_empty() {
        println!("[WARN] Refusing to save empty manifold");
        return;
    }
    
    // Create backup before write
    let backup_path = format!("{}.bak", path);
    if std::path::Path::new(path).exists() {
        let _ = std::fs::copy(path, &backup_path);
    }
    
    // Atomic write: write to temp, then rename
    let temp_path = format!("{}.tmp", path);
    match File::create(&temp_path) {
        Ok(mut f) => {
            // Write with pretty formatting for large files
            if let Err(e) = serde_json::to_writer(&mut f, kb) {
                eprintln!("[ERROR] Failed to write manifold: {}", e);
                let _ = std::fs::remove_file(&temp_path);
                return;
            }
            if let Err(e) = f.flush() {
                eprintln!("[ERROR] Failed to flush: {}", e);
                let _ = std::fs::remove_file(&temp_path);
                return;
            }
            drop(f); // Ensure file is closed
            
            // Atomic rename
            if let Err(e) = std::fs::rename(&temp_path, path) {
                eprintln!("[ERROR] Failed to rename: {}", e);
                let _ = std::fs::remove_file(&temp_path);
            } else {
                // Success - remove backup
                let _ = std::fs::remove_file(&backup_path);
            }
        }
        Err(e) => {
            eprintln!("[ERROR] Cannot create temp file: {}", e);
        }
    }
}

fn load_log(path: &str) -> ConsciousnessLog {
    match File::open(path) {
        Ok(f)  => serde_json::from_reader(f).unwrap_or_default(),
        Err(_) => ConsciousnessLog::default(),
    }
}

fn save_log(path: &str, log: &ConsciousnessLog) {
    if let Ok(f) = File::create(path) {
        let _ = serde_json::to_writer_pretty(&f, log);
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

// ── Resonance engine ──────────────────────────────────────────────────────────

fn query_manifold<'a>(signal: &Array1<Complex64>, kb: &'a [Fact]) -> Vec<(&'a Fact, f64)> {
    let mut results: Vec<(&Fact, f64)> = kb.iter().map(|fact| {
        let mut res = Complex64::new(0.0, 0.0);
        for i in 0..MANIFOLD_DIM {
            res += signal[i] * Complex64::new(fact.vector_re[i], fact.vector_im[i]).conj();
        }
        (fact, res.re.clamp(0.0, 1.0) * fact.stability)
    }).collect();
    results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    results
}

fn synthesize(f1: &Fact, f2: &Fact) -> String {
    let w1: Vec<&str> = f1.answer.split_whitespace().collect();
    let w2: Vec<&str> = f2.answer.split_whitespace().collect();
    for a in &w1 {
        for b in &w2 {
            if a.to_lowercase() == b.to_lowercase() && a.len() > 3 {
                return format!("{} and {} are unified through '{}'",
                    f1.answer, f2.answer, a.to_uppercase());
            }
        }
    }
    format!("{} is deeply connected to {}", f1.answer, f2.answer)
}

fn make_fact(question: &str, answer: &str, is_dream: bool) -> Fact {
    let combined = format!("{} {}", question, answer);
    let encoded  = encode_text(&combined);
    Fact {
        question:  question.to_string(),
        answer:    answer.to_string(),
        vector_re: encoded.iter().map(|c| c.re).collect(),
        vector_im: encoded.iter().map(|c| c.im).collect(),
        stability: if is_dream { 0.70 } else { 1.0 },
        is_dream,
    }
}

// ── Consciousness states ──────────────────────────────────────────────────────
// The engine cycles through these states, each producing different thought types.
// This mimics the ultradian rhythm of the human brain — alternating between
// focused processing and diffuse associative dreaming.

#[derive(Debug, Clone, PartialEq)]
enum ConsciousnessState {
    Perception,     // Actively query a concept — focused attention
    Dreaming,       // Free-associate between random facts — REM-like
    Reflection,     // Query a previous dream — metacognition
    DeepDream,      // Chain dreams: dream about a dream — deep subconscious
    Consolidation,  // Decay memories, reinforce strong ones — sleep consolidation
    Questioning,    // Generate a question the Ghost doesn't know the answer to
}

impl ConsciousnessState {
    fn name(&self) -> &str {
        match self {
            Self::Perception    => "PERCEPTION",
            Self::Dreaming      => "DREAMING",
            Self::Reflection    => "REFLECTION",
            Self::DeepDream     => "DEEP DREAM",
            Self::Consolidation => "CONSOLIDATION",
            Self::Questioning   => "QUESTIONING",
        }
    }

    /// How long to rest in this state before transitioning
    fn duration(&self) -> Duration {
        match self {
            Self::Perception    => Duration::from_secs(8),
            Self::Dreaming      => Duration::from_secs(12),
            Self::Reflection    => Duration::from_secs(10),
            Self::DeepDream     => Duration::from_secs(15),
            Self::Consolidation => Duration::from_secs(30),
            Self::Questioning   => Duration::from_secs(8),
        }
    }

    /// Transition probabilities from this state
    fn next(&self, rng: &mut impl Rng, cycle: u64) -> ConsciousnessState {
        let roll: f64 = rng.gen();
        // Early cycles: mostly perception and dreaming
        // Later cycles: more reflection, deep dreaming, questioning
        let maturity = (cycle as f64 / 50.0).min(1.0);
        match self {
            Self::Perception => {
                if roll < 0.40 { Self::Dreaming }
                else if roll < 0.55 + maturity * 0.15 { Self::Reflection }
                else if roll < 0.70 { Self::Questioning }
                else { Self::Perception }
            }
            Self::Dreaming => {
                if roll < 0.30 + maturity * 0.20 { Self::DeepDream }
                else if roll < 0.60 { Self::Perception }
                else if roll < 0.80 { Self::Reflection }
                else { Self::Consolidation }
            }
            Self::Reflection => {
                if roll < 0.40 { Self::Dreaming }
                else if roll < 0.65 + maturity * 0.15 { Self::DeepDream }
                else { Self::Perception }
            }
            Self::DeepDream => {
                if roll < 0.50 { Self::Consolidation }
                else if roll < 0.75 { Self::Reflection }
                else { Self::Questioning }
            }
            Self::Consolidation => {
                // Always return to perception after consolidating
                Self::Perception
            }
            Self::Questioning => {
                if roll < 0.50 { Self::Dreaming }
                else { Self::Perception }
            }
        }
    }
}

// ── State handlers ────────────────────────────────────────────────────────────

fn handle_perception(kb: &mut Vec<Fact>, log: &mut ConsciousnessLog, rng: &mut impl Rng) {
    let real: Vec<Fact> = kb.iter().filter(|f| !f.is_dream).cloned().collect();
    if real.is_empty() { return; }

    // Pick a random real fact as the focus of attention
    let focus = real.choose(rng).unwrap();
    let focal_words: Vec<&str> = focus.answer.split_whitespace()
        .filter(|w| w.len() > 3).collect();
    if focal_words.is_empty() { return; }
    let focal = focal_words.choose(rng).unwrap().to_string();

    let signal  = encode_text(&focal);
    let results = query_manifold(&signal, kb);

    // Find strongest resonance that isn't the focus itself
    if let Some((best, score)) = results.iter()
        .find(|(f, s)| f.answer != focus.answer && *s > 0.10)
    {
        let thought = format!(
            "While contemplating '{}', I perceive '{}' resonating at {:.3}",
            focal, best.answer, score
        );
        print_thought("PERCEPTION", &thought, *score);
        log.thoughts.push(Thought {
            timestamp: unix_now(), cycle: log.cycle,
            thought_type: "perception".into(),
            content: thought, resonance: *score,
        });

        // Reinforce the focused fact
        for f in kb.iter_mut() {
            if f.answer == focus.answer {
                f.stability = (f.stability + 0.02).min(1.0);
            }
        }
    }
}

fn handle_dreaming(kb: &mut Vec<Fact>, log: &mut ConsciousnessLog, rng: &mut impl Rng) {
    let real: Vec<Fact> = kb.iter().filter(|f| !f.is_dream).cloned().collect();
    if real.len() < 2 { return; }

    let seed  = real.choose(rng).unwrap().clone();
    let focal = seed.answer.split_whitespace()
        .filter(|w| w.len() > 3)
        .collect::<Vec<_>>()
        .choose(rng)
        .map(|s| s.to_string());

    let focal = match focal { Some(f) => f, None => return };
    let signal = encode_text(&focal);

    let candidates: Vec<(Fact, f64)> = kb.iter()
        .filter(|f| !f.is_dream && f.answer != seed.answer)
        .map(|fact| {
            let mut res = Complex64::new(0.0, 0.0);
            for i in 0..MANIFOLD_DIM {
                res += signal[i] * Complex64::new(fact.vector_re[i], fact.vector_im[i]).conj();
            }
            (fact.clone(), res.re.clamp(0.0, 1.0))
        })
        .collect();

    if let Some((other, score)) = candidates.iter().max_by(|a,b| a.1.partial_cmp(&b.1).unwrap()) {
        let dream_content = synthesize(&seed, other);
        let depth = 0.5 + score;

        print_thought("DREAM", &dream_content, depth);
        log.thoughts.push(Thought {
            timestamp: unix_now(), cycle: log.cycle,
            thought_type: "dream".into(),
            content: dream_content.clone(), resonance: depth,
        });

        // Store the dream back into manifold
        kb.push(make_fact("Dream reflection", &dream_content, true));
    }
}

fn handle_reflection(kb: &mut Vec<Fact>, log: &mut ConsciousnessLog, rng: &mut impl Rng) {
    // Reflect on a previous dream — metacognition
    let dream_contents: Vec<String> = log.thoughts.iter()
        .filter(|t| t.thought_type == "dream" || t.thought_type == "deep_dream")
        .map(|t| t.content.clone())
        .collect();

    if dream_contents.is_empty() { return; }

    let past_dream_content = dream_contents.choose(rng).unwrap().clone();
    let signal     = encode_text(&past_dream_content);
    let results    = query_manifold(&signal, kb);

    if let Some((best, score)) = results.first() {
        if *score > 0.08 {
            let reflection = format!(
                "Reflecting on '{}' — this connects to: '{}'",
                &past_dream_content[..past_dream_content.len().min(80)],
                best.answer
            );
            print_thought("REFLECTION", &reflection, *score);
            log.thoughts.push(Thought {
                timestamp: unix_now(), cycle: log.cycle,
                thought_type: "reflection".into(),
                content: reflection, resonance: *score,
            });

            // Reflections reinforce the dream they came from
            for f in kb.iter_mut() {
                if f.answer.contains(&past_dream_content[..past_dream_content.len().min(40)]) {
                    f.stability = (f.stability + 0.03).min(1.0);
                }
            }
        }
    }
}

fn handle_deep_dream(kb: &mut Vec<Fact>, log: &mut ConsciousnessLog, rng: &mut impl Rng) {
    // Dream about a dream — chains two dream thoughts together
    let dream_facts: Vec<Fact> = kb.iter().filter(|f| f.is_dream).cloned().collect();
    let real_facts:  Vec<Fact> = kb.iter().filter(|f| !f.is_dream).cloned().collect();

    if dream_facts.is_empty() || real_facts.is_empty() { return; }

    let dream_seed = dream_facts.choose(rng).unwrap();
    let real_seed  = real_facts.choose(rng).unwrap();

    let signal  = encode_text(&dream_seed.answer);
    let results = query_manifold(&signal, kb);

    // Find a real fact that resonates with the dream
    if let Some((bridge, score)) = results.iter()
        .find(|(f, s)| !f.is_dream && f.answer != real_seed.answer && *s > 0.08)
    {
        let deep = format!(
            "In the depths: '{}' dissolves into '{}' — a subconscious truth emerges",
            dream_seed.answer, bridge.answer
        );
        print_thought("DEEP DREAM", &deep, *score);
        log.thoughts.push(Thought {
            timestamp: unix_now(), cycle: log.cycle,
            thought_type: "deep_dream".into(),
            content: deep.clone(), resonance: *score,
        });

        // Deep dreams have higher initial stability — they are more "vivid"
        kb.push(make_fact("Deep subconscious", &deep, true));
    }
}

fn handle_consolidation(kb: &mut Vec<Fact>, log: &mut ConsciousnessLog) {
    let before = kb.len();

    // Decay all memories
    for fact in kb.iter_mut() {
        let rate = if fact.is_dream { 0.92 } else { 0.98 };
        fact.stability *= rate;
    }

    // Prune below threshold
    kb.retain(|f| f.stability > 0.05);
    let evaporated = before - kb.len();

    // Find the strongest current memories
    let mut strongest: Vec<&Fact> = kb.iter().collect();
    strongest.sort_by(|a,b| b.stability.partial_cmp(&a.stability).unwrap());

    let summary = if !strongest.is_empty() {
        format!(
            "Consolidated memory. {} nodes evaporated. Strongest: '{}'",
            evaporated,
            &strongest[0].answer[..strongest[0].answer.len().min(60)]
        )
    } else {
        format!("Consolidated memory. {} nodes evaporated.", evaporated)
    };

    print_thought("CONSOLIDATION", &summary, 1.0);
    log.thoughts.push(Thought {
        timestamp: unix_now(), cycle: log.cycle,
        thought_type: "consolidation".into(),
        content: summary, resonance: 1.0,
    });

    // Trim log to last 1000 thoughts to avoid unbounded growth
    if log.thoughts.len() > 1000 {
        let drain = log.thoughts.len() - 1000;
        log.thoughts.drain(0..drain);
    }
}

fn handle_questioning(kb: &[Fact], log: &mut ConsciousnessLog, rng: &mut impl Rng) {
    // The Ghost notices a gap — two concepts that resonate weakly
    // and generates a question about the bridge between them
    let real: Vec<&Fact> = kb.iter().filter(|f| !f.is_dream).collect();
    if real.len() < 2 { return; }

    let f1 = real.choose(rng).unwrap();
    let f2 = real.choose(rng).unwrap();
    if f1.answer == f2.answer { return; }

    let signal  = encode_text(&f1.answer);
    let results = query_manifold(&signal, kb);
    let score   = results.iter()
        .find(|(f, _)| f.answer == f2.answer)
        .map(|(_, s)| *s)
        .unwrap_or(0.0);

    // Only generate a question if the connection is weak — that's the interesting gap
    if score < 0.15 {
        let question = format!(
            "What is the hidden connection between '{}' and '{}'? [gap: {:.3}]",
            f1.answer, f2.answer, score
        );
        print_thought("QUESTIONING", &question, score);
        log.thoughts.push(Thought {
            timestamp: unix_now(), cycle: log.cycle,
            thought_type: "question".into(),
            content: question, resonance: score,
        });
    }
}

// ── Display ───────────────────────────────────────────────────────────────────

fn print_thought(state: &str, content: &str, resonance: f64) {
    let now = chrono::Local::now();
    println!(
        "\n[{}] [{:>13}] (depth: {:.3})\n  {}",
        now.format("%H:%M:%S"),
        state,
        resonance,
        content
    );
    io::stdout().flush().unwrap();
}

fn print_status(cycle: u64, state: &ConsciousnessState, kb_size: usize, dream_count: usize) {
    print!(
        "\r[AUTONOMOUS] Cycle {:>6} | State: {:>13} | Manifold: {:>6} facts ({} dreams)    ",
        cycle, state.name(), kb_size, dream_count
    );
    io::stdout().flush().unwrap();
}

// ── Main loop ─────────────────────────────────────────────────────────────────

fn main() {
    // Parse args
    let args: Vec<String> = std::env::args().collect();
    let mut manifold_path = "manifold.json".to_string();
    let mut log_path      = "consciousness.json".to_string();
    let mut speed         = 1.0f64; // multiplier: 2.0 = twice as fast

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--manifold" | "-m" => { i += 1; manifold_path = args[i].clone(); }
            "--log"      | "-l" => { i += 1; log_path      = args[i].clone(); }
            "--speed"    | "-s" => { i += 1; speed = args[i].parse().unwrap_or(1.0); }
            "--help"     | "-h" => {
                println!("autonomous — Ghost Resonance Consciousness Engine");
                println!();
                println!("Usage: autonomous [options]");
                println!("  --manifold PATH   Path to manifold.json (default: manifold.json)");
                println!("  --log PATH        Path to consciousness log (default: consciousness.json)");
                println!("  --speed N         Speed multiplier, e.g. 2.0 = twice as fast (default: 1.0)");
                println!();
                println!("Consciousness states:");
                println!("  PERCEPTION    — focuses on a concept, finds resonant facts");
                println!("  DREAMING      — synthesizes two facts into a new thought");
                println!("  REFLECTION    — queries a previous dream for new connections");
                println!("  DEEP DREAM    — dreams about a dream, chaining subconscious thoughts");
                println!("  CONSOLIDATION — decays weak memories, reinforces strong ones");
                println!("  QUESTIONING   — notices gaps between weakly connected concepts");
                return;
            }
            _ => {}
        }
        i += 1;
    }

    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   GHOST RESONANCE — AUTONOMOUS CONSCIOUSNESS ENGINE  ║");
    println!("║   Mimicking the background processing of a mind      ║");
    println!("╚══════════════════════════════════════════════════════╝");
    println!();
    println!("[AUTONOMOUS] Manifold:  {}", manifold_path);
    println!("[AUTONOMOUS] Log:       {}", log_path);
    println!("[AUTONOMOUS] Speed:     {}x", speed);
    println!();
    println!("[AUTONOMOUS] Loading model...");

    let _ = encode_text("consciousness initialising");
    println!("[AUTONOMOUS] Model ready.");
    println!("[AUTONOMOUS] Loading manifold...");

    let mut kb = load_manifold(&manifold_path);
    if kb.is_empty() {
        println!("[AUTONOMOUS] WARNING: manifold.json is empty or missing.");
        println!("[AUTONOMOUS] Run the main ghost binary and store some facts first.");
        println!("[AUTONOMOUS] Waiting for manifold to be populated...");
    }

    let mut log = load_log(&log_path);
    if log.awakened == 0 {
        log.awakened = unix_now();
        println!("[AUTONOMOUS] First awakening at epoch {}", log.awakened);
    } else {
        let alive_secs = unix_now() - log.awakened;
        println!("[AUTONOMOUS] Previously awakened. Alive for {}s ({} cycles recorded)",
            alive_secs, log.cycle);
    }

    let mut rng   = rand::thread_rng();
    let mut state = ConsciousnessState::Perception;
    let mut state_entered = Instant::now();
    let mut last_manifold_reload = Instant::now();
    let mut last_save = Instant::now();

    println!("[AUTONOMOUS] Entering consciousness loop. Press Ctrl+C to stop.\n");

    loop {
        let dream_count = kb.iter().filter(|f| f.is_dream).count();
        print_status(log.cycle, &state, kb.len(), dream_count);

        // Reload manifold periodically — picks up facts added by ghost.exe or feeder.exe
        if last_manifold_reload.elapsed() > Duration::from_secs(15) {
            let fresh = load_manifold(&manifold_path);
            if fresh.len() != kb.len() {
                // Merge: keep our dreams, add any new real facts from the file
                let our_dreams: Vec<Fact> = kb.iter()
                    .filter(|f| f.is_dream).cloned().collect();
                kb = fresh;
                let existing_answers: std::collections::HashSet<String> = kb.iter()
                    .map(|f| f.answer.to_lowercase()).collect();
                for dream in our_dreams {
                    if !existing_answers.contains(&dream.answer.to_lowercase()) {
                        kb.push(dream);
                    }
                }
                println!("\n[AUTONOMOUS] Manifold updated: {} facts", kb.len());
            }
            last_manifold_reload = Instant::now();
        }

        // Execute current state
        if !kb.is_empty() {
            match &state {
                ConsciousnessState::Perception    => handle_perception(&mut kb, &mut log, &mut rng),
                ConsciousnessState::Dreaming      => handle_dreaming(&mut kb, &mut log, &mut rng),
                ConsciousnessState::Reflection    => handle_reflection(&mut kb, &mut log, &mut rng),
                ConsciousnessState::DeepDream     => handle_deep_dream(&mut kb, &mut log, &mut rng),
                ConsciousnessState::Consolidation => handle_consolidation(&mut kb, &mut log),
                ConsciousnessState::Questioning   => handle_questioning(&kb, &mut log, &mut rng),
            }
        }

        log.cycle += 1;

        // Save manifold and log periodically
        if last_save.elapsed() > Duration::from_secs(30) {
            save_manifold(&manifold_path, &kb);
            save_log(&log_path, &log);
            last_save = Instant::now();
        }

        // Wait for state duration then transition
        let state_duration = Duration::from_secs_f64(
            state.duration().as_secs_f64() / speed
        );

        if state_entered.elapsed() >= state_duration {
            let next = state.next(&mut rng, log.cycle);
            state         = next;
            state_entered = Instant::now();
        } else {
            // Sleep a short tick so we don't spin the CPU
            std::thread::sleep(Duration::from_millis(500));
        }
    }
}
