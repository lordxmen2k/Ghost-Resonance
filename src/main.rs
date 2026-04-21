use num_complex::Complex64;
use ndarray::{Array1, Array2, Axis};
use std::f64::consts::PI;
use std::io::{self, Write};
use std::fs::File;
use serde::{Serialize, Deserialize};
use rand::seq::SliceRandom;
use ort::session::Session;
use ort::value::Tensor;
use ort::inputs;
use tokenizers::Tokenizer;

pub const MANIFOLD_DIM: usize = 192;

use std::sync::{Mutex, OnceLock};
use std::time::Instant;

// --- Struct Definition ---
pub struct Encoder {
    session: Mutex<Session>,
    tokenizer: Tokenizer,
}

// --- Static ---
static ENCODER: OnceLock<Encoder> = OnceLock::new();

// --- Initialization ---

use std::path::PathBuf;
use std::fs;

fn download_file(url: &str, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    if path.exists() {
        println!("[DEBUG] File already exists: {:?}", path);
        return Ok(());
    }
    
    println!("[SYSTEM] Downloading {}...", url);
    let response = reqwest::blocking::get(url)?;
    let bytes = response.bytes()?;
    
    fs::create_dir_all(path.parent().unwrap())?;
    let mut file = fs::File::create(path)?;
    file.write_all(&bytes)?;
    println!("[SYSTEM] Download complete: {:?}", path);
    Ok(())
}

fn get_encoder() -> &'static Encoder {
    ENCODER.get_or_init(|| {
        let model_dir = PathBuf::from("model");
        let model_path = model_dir.join("model.onnx");
        let tok_path = model_dir.join("tokenizer.json");
        
        // Use sentence-transformers repo (verified working)
        let model_url = "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/onnx/model.onnx";
        let tok_url = "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/tokenizer.json";
        
        // Download if missing
        if !model_path.exists() {
            println!("[SYSTEM] Downloading model.onnx (90MB)...");
            if let Err(e) = download_file(model_url, &model_path) {
                panic!("Failed to download model: {}. Check internet connection.", e);
            }
        }
        if !tok_path.exists() {
            println!("[SYSTEM] Downloading tokenizer.json...");
            if let Err(e) = download_file(tok_url, &tok_path) {
                panic!("Failed to download tokenizer: {}. Check internet connection.", e);
            }
        }

        println!("[DEBUG] Loading model from: {:?}", model_path);
        let t0 = std::time::Instant::now();
        
        println!("[DEBUG] Creating session builder...");
        let mut builder = Session::builder()
            .expect("Failed to create session builder");
        println!("[DEBUG] Session builder created in {:?}", t0.elapsed());
        
        println!("[DEBUG] Committing model from file...");
        let t1 = std::time::Instant::now();
        let session = builder
            .commit_from_file(&model_path)
            .expect("Cannot open model");
        println!("[DEBUG] Model committed in {:?}", t1.elapsed());

        println!("[DEBUG] Model loaded in {:?}", t0.elapsed());

        let tokenizer = Tokenizer::from_file(&tok_path)
            .expect("Cannot open tokenizer");

        Encoder { 
            session: Mutex::new(session),
            tokenizer 
        }
    })
}

fn mean_pool(token_embeddings: &[f32], attention_mask: &[i64], seq_len: usize, hidden: usize) -> Vec<f32> {
    let mut pooled = vec![0_f32; hidden];
    let mut count = 0_f32;
    for t in 0..seq_len {
        if attention_mask[t] == 0 { continue; }
        for h in 0..hidden {
            pooled[h] += token_embeddings[t * hidden + h];
        }
        count += 1.0;
    }
    if count > 0.0 { pooled.iter_mut().for_each(|v| *v /= count); }
    let norm: f32 = pooled.iter().map(|v| v * v).sum::<f32>().sqrt();
    if norm > 0.0 { pooled.iter_mut().for_each(|v| *v /= norm); }
    pooled
}

fn encode_text(text: &str) -> Array1<Complex64> {
    let enc = get_encoder();

    let encoding = enc.tokenizer.encode(text, true).expect("Tokenisation failed");

    let ids:      Vec<i64> = encoding.get_ids().iter().map(|&x| x as i64).collect();
    let mask:     Vec<i64> = encoding.get_attention_mask().iter().map(|&x| x as i64).collect();
    let type_ids: Vec<i64> = encoding.get_type_ids().iter().map(|&x| x as i64).collect();
    let seq_len = ids.len();

    let ids_arr      = Array2::from_shape_vec((1, seq_len), ids).unwrap();
    let mask_arr     = Array2::from_shape_vec((1, seq_len), mask.clone()).unwrap();
    let type_ids_arr = Array2::from_shape_vec((1, seq_len), type_ids).unwrap();

    let ids_t      = Tensor::from_array(ids_arr).unwrap();
    let mask_t     = Tensor::from_array(mask_arr).unwrap();
    let type_ids_t = Tensor::from_array(type_ids_arr).unwrap();

    // CRITICAL FIX: Lock session, run inference, extract data, then drop lock
    let vec_data: Vec<f32> = {
        let mut session = enc.session
            .lock()
            .expect("Session lock poisoned");

        let outputs = session
            .run(inputs![ids_t, mask_t, type_ids_t])
            .expect("ONNX inference failed");

        let (_shape, data) = outputs[0].try_extract_tensor::<f32>().unwrap();
        data.iter().copied().collect()
    }; // MutexGuard dropped here, but data is already copied to vec_data

    let embedding = mean_pool(&vec_data, &mask, seq_len, 384);

    let mut vec: Array1<Complex64> = Array1::zeros(MANIFOLD_DIM);
    for i in 0..MANIFOLD_DIM {
        vec[i] = Complex64::new(embedding[2 * i] as f64, embedding[2 * i + 1] as f64);
    }
    vec
}

fn encode_lexical(text: &str, dim: usize) -> Array1<Complex64> {
    let stop_words = ["what","is","the","of","a","how","does","who","if","an","are","to","it","in"];
    let lowered = text.to_lowercase();
    let words: Vec<&str> = lowered.split_whitespace()
        .filter(|w| !stop_words.contains(w)).collect();
    let mut vec: Array1<Complex64> = Array1::zeros(dim);
    for word in &words {
        let mut seed: u64 = 0x811C9DC5;
        for c in word.chars() { seed ^= c as u64; seed = seed.wrapping_mul(0x01000193); }
        for (j, c) in word.chars().enumerate() {
            let node = (seed as usize + j * 127) % dim;
            let angle = ((c as u32 as f64) / 255.0) * 2.0 * PI - PI;
            vec[node] += Complex64::from_polar(1.1, angle);
        }
    }
    let norm = vec.mapv(|x| x.norm_sqr()).sum().sqrt();
    if norm > 0.0 { vec / Complex64::new(norm, 0.0) } else { vec }
}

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

/// Load manifold with progress indication for large files
fn load_manifold_streaming(path: &str) -> Vec<Fact> {
    use std::io::Read;
    
    let metadata = std::fs::metadata(path);
    let file_size_mb = metadata.as_ref().map(|m| m.len() / 1_048_576).unwrap_or(0);
    
    if file_size_mb > 100 {
        println!("[SYSTEM] Large manifold detected ({} MB), loading with progress...", file_size_mb);
    }
    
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
                    let new_mb = buffer.len() / 1_048_576;
                    if new_mb > read_mb {
                        read_mb = new_mb;
                        print!("\r[SYSTEM] Reading: {} / {} MB", read_mb, file_size_mb);
                        std::io::stdout().flush().unwrap();
                    }
                }
                Err(e) => {
                    eprintln!("\n[WARN] Read error: {}", e);
                    break;
                }
            }
        }
        println!(); // newline after progress
        
        // Parse the loaded buffer
        println!("[SYSTEM] Parsing JSON...");
        match serde_json::from_slice::<Vec<Fact>>(&buffer) {
            Ok(mut facts) => {
                for f in &mut facts { if f.stability == 0.0 { f.stability = 1.0; } }
                println!("[SYSTEM] Loaded {} facts", facts.len());
                facts
            }
            Err(e) => {
                eprintln!("[ERROR] Parse error: {}", e);
                Vec::new()
            }
        }
    } else {
        // Small file - normal load
        match serde_json::from_reader::<_, Vec<Fact>>(file) {
            Ok(mut facts) => {
                for f in &mut facts { if f.stability == 0.0 { f.stability = 1.0; } }
                facts
            }
            Err(_) => Vec::new(),
        }
    }
}

struct GhostManifold {
    dim:            usize,
    ghost_states:   Array2<Complex64>,
    knowledge_base: Vec<Fact>,
    frequencies:    Vec<f64>,
}

impl GhostManifold {
    fn new(num_ghosts: usize) -> Self {
        let dim = MANIFOLD_DIM;
        let mut states = Array2::zeros((num_ghosts, dim));
        let mut freq = Vec::new();
        for i in 0..num_ghosts {
            freq.push(rand::random::<f64>() * 0.3);
            for j in 0..dim {
                states[[i, j]] = Complex64::from_polar(1.0, rand::random::<f64>() * 2.0 * PI);
            }
        }
        let kb = load_manifold_streaming("manifold.json");
        GhostManifold { dim, ghost_states: states, knowledge_base: kb, frequencies: freq }
    }

    fn teach_fact(&mut self, question: &str, answer: &str) {
        let combined = format!("{} {}", question, answer);
        let encoded = encode_text(&combined);
        let fact = Fact {
            question:  question.to_string(),
            answer:    answer.to_string(),
            vector_re: encoded.iter().map(|c| c.re).collect(),
            vector_im: encoded.iter().map(|c| c.im).collect(),
            stability: 1.0,
            is_dream:  false,
        };
        self.knowledge_base.push(fact);
        self.save();
    }

    fn decay_memories(&mut self) {
        for fact in &mut self.knowledge_base {
            fact.stability *= if fact.is_dream { 0.94 } else { 0.97 };
        }
        let before = self.knowledge_base.len();
        self.knowledge_base.retain(|f| f.stability > 0.1);
        let lost = before - self.knowledge_base.len();
        if lost > 0 { println!("\n[SYSTEM] Entropy: {} nodes evaporated.", lost); }
    }

    fn save(&self) {
        use std::io::Write;
        
        if self.knowledge_base.is_empty() {
            return;
        }
        
        // Create backup
        let backup_path = "manifold.json.bak";
        let _ = std::fs::copy("manifold.json", backup_path);
        
        // Atomic write
        let temp_path = "manifold.json.tmp";
        match File::create(temp_path) {
            Ok(mut file) => {
                if serde_json::to_writer_pretty(&mut file, &self.knowledge_base).is_ok() {
                    let _ = file.flush();
                    drop(file);
                    let _ = std::fs::rename(temp_path, "manifold.json");
                    let _ = std::fs::remove_file(backup_path);
                } else {
                    let _ = std::fs::remove_file(temp_path);
                }
            }
            Err(_) => {}
        }
    }

    fn dream(&mut self) -> Option<(String, f64)> {
        let real_facts: Vec<Fact> = self.knowledge_base.iter()
            .filter(|f| !f.is_dream).cloned().collect();
        if real_facts.len() < 2 { return None; }
        let seed = real_facts.choose(&mut rand::thread_rng())?.clone();
        let focal_words: Vec<&str> = seed.answer.split_whitespace()
            .filter(|w| w.len() > 3).collect();
        if focal_words.is_empty() { return None; }
        let focal = focal_words.choose(&mut rand::thread_rng())?.to_string();
        let sig = encode_text(&focal);
        let mut candidates: Vec<(Fact, f64)> = self.knowledge_base.iter()
            .filter(|f| !f.is_dream && f.answer != seed.answer)
            .map(|fact| {
                let mut res = Complex64::new(0.0, 0.0);
                for i in 0..self.dim {
                    res += sig[i] * Complex64::new(fact.vector_re[i], fact.vector_im[i]).conj();
                }
                (fact.clone(), res.re.clamp(0.0, 1.0))
            }).collect();
        candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        candidates.first().map(|(other, score)| (synthesize(&seed, other), 0.5 + score))
    }


    fn internal_query_semantic(&self, text: &str) -> Vec<(Fact, f64)> {
        let sig = encode_text(text);
        let mut results: Vec<(Fact, f64)> = self.knowledge_base.iter().map(|fact| {
            let mut res = Complex64::new(0.0, 0.0);
            for i in 0..self.dim {
                res += sig[i] * Complex64::new(fact.vector_re[i], fact.vector_im[i]).conj();
            }
            let score = (res.re * fact.stability).clamp(0.0, 1.0);
            (fact.clone(), score)
        }).collect();
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        results
    }

    fn query(&mut self, input_text: &str) -> Vec<(Fact, f64)> {
        self.decay_memories();
        let input_signal = encode_text(input_text);

        let mut modulation: Array1<Complex64> =
            Array1::from_elem(self.dim, Complex64::new(1.0, 0.0));
        for (i, freq) in self.frequencies.iter().enumerate() {
            let drift = Complex64::from_polar(0.1, freq * 1.0);
            let ghost_row = self.ghost_states.index_axis(Axis(0), i);
            for j in 0..self.dim { modulation[j] += ghost_row[j] * drift; }
        }

        let mut results: Vec<(Fact, f64)> = self.knowledge_base.iter_mut().map(|fact| {
            let mut res = Complex64::new(0.0, 0.0);
            for i in 0..self.dim {
                let vec_i = Complex64::new(fact.vector_re[i], fact.vector_im[i]);
                res += (input_signal[i] * modulation[i]) * vec_i.conj();
            }
            let raw = res.re.clamp(0.0, 1.0);
            let score = raw * fact.stability;
            if raw > 0.75 { fact.stability = (fact.stability + 0.05).min(1.0); }
            (fact.clone(), score)
        }).collect();
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        results
    }
}

fn synthesize(f1: &Fact, f2: &Fact) -> String {
    let w1: Vec<&str> = f1.answer.split_whitespace().collect();
    let w2: Vec<&str> = f2.answer.split_whitespace().collect();
    for a in &w1 {
        for b in &w2 {
            if a.to_lowercase() == b.to_lowercase() && a.len() > 3 {
                return format!("{} — SHARES PROPERTY '{}' WITH — {}",
                    f1.answer.to_uppercase(), a.to_uppercase(), f2.answer.to_uppercase());
            }
        }
    }
    format!("{} INTERCONNECTED WITH {}", f1.answer.to_uppercase(), f2.answer.to_uppercase())
}

fn main() {
    println!("--- GHOST AI: 192-D SYNTHESIS MANIFOLD (v4.5.0) ---");
    println!("--- [ENCODER: all-MiniLM-L6-v2 via ONNX Runtime] ---");
    println!("[SYSTEM] Loading model... (first run may take a moment)");
    
    let t0 = Instant::now();
    let _ = encode_text("initialise");
    println!("[SYSTEM] Model ready in {:?}.\n", t0.elapsed());

    let mut manifold = GhostManifold::new(16);

    loop {
        print!("\n>> ");
        io::stdout().flush().unwrap();
        let mut raw = String::new();
        io::stdin().read_line(&mut raw).unwrap();
        let trimmed = raw.trim();
        let upper = trimmed.to_uppercase();

        if upper == "EXIT" { break; }

        if upper == "DREAM" {
            match manifold.dream() {
                Some((thought, depth)) => {
                    println!("\n[GHOST] *** MANUAL DREAM ACCESS ***");
                    println!("[GHOST] DREAM: {}", thought);
                    println!("[GHOST] DEPTH: {:.2}", depth);
                    let enc = encode_text(&thought);
                    manifold.knowledge_base.push(Fact {
                        question:  "Manual Reflection".to_string(),
                        answer:    thought,
                        vector_re: enc.iter().map(|c| c.re).collect(),
                        vector_im: enc.iter().map(|c| c.im).collect(),
                        stability: 0.75,
                        is_dream:  true,
                    });
                    println!("[SYSTEM] Manual epiphany logged.");
                }
                None => println!("[GHOST] ... the subconscious is quiet."),
            }
            continue;
        }

        if upper.starts_with("STORE:") {
            let parts: Vec<&str> = trimmed[6..].split('|').collect();
            if parts.len() == 2 {
                manifold.teach_fact(parts[0].trim(), parts[1].trim());
                println!("[SYSTEM] Lattice Node Signature Created.");
            } else {
                println!("[SYSTEM] Format: STORE: question | answer");
            }
        } else if upper.starts_with("QUERY:") {
            let term = trimmed[6..].trim();
            let results = manifold.query(term);
            if let Some((primary, p_score)) = results.get(0) {
                if *p_score > 0.20 {
                    if let Some((secondary, s_score)) = results.get(1) {
                        if primary.answer != secondary.answer && *s_score > p_score * 0.92 {
                            println!("[GHOST] *** EMERGENT SYNTHESIS ***");
                            println!("[GHOST] THOUGHT: {} (Resonance: {:.2} + {:.2})",
                                synthesize(primary, secondary), p_score, s_score);
                            continue;
                        }
                    }
                    let src = if primary.is_dream { "[SUBCONSCIOUS]" } else { "[FACT]" };
                    println!("[GHOST] {} RESPONSE: {} (Resonance: {:.2} | Stability: {:.2})",
                        src, primary.answer.to_uppercase(), p_score, primary.stability);
                } else {
                    println!("[GHOST] ... silence ({:.2}) ...", p_score);
                }
            }
        }

        manifold.save();
        // Autonomous dream: fires randomly after real interactions
        if rand::random::<f32>() < 0.40 {
            if let Some((thought, depth)) = manifold.dream() {
                println!("\n[GHOST] *** DREAM SYNTHESIS ***");
                println!("[GHOST] DREAM: {}", thought);
                println!("[GHOST] DEPTH: {:.2}", depth);
                let enc = encode_text(&thought);
                manifold.knowledge_base.push(Fact {
                    question:  "Self-Reflection".to_string(),
                    answer:    thought,
                    vector_re: enc.iter().map(|c| c.re).collect(),
                    vector_im: enc.iter().map(|c| c.im).collect(),
                    stability: 0.75,
                    is_dream:  true,
                });
                manifold.save();
                println!("[SYSTEM] Dream logged.");
            }
        }
    }
}