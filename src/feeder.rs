//! feeder.rs — Bulk dataset importer for Ghost Resonance
//!
//! Usage:
//!   feeder --dataset conceptnet --file data/conceptnet.csv
//!   feeder --dataset squad     --file data/squad.json
//!   feeder --dataset wordnet   --file data/wordnet.csv
//!   feeder --dataset wikidata  --file data/wikidata.json
//!   feeder --dataset qa        --file data/custom.tsv
//!   feeder --dataset auto      --file data/anything.*   (auto-detect)
//!
//! Adds to Cargo.toml:
//!   csv      = "1.3"
//!   clap     = { version = "4", features = ["derive"] }
//!
//! Shares model/ and manifold.json with the main ghost binary.

use num_complex::Complex64;
use ndarray::{Array1, Array2};

use std::fs::File;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use serde::{Serialize, Deserialize};
use ort::session::Session;
use ort::value::Tensor;
use ort::inputs;
use tokenizers::Tokenizer;
use std::sync::{Mutex, OnceLock};

// ── Shared manifold types (must match main.rs) ──────────────────────────────

pub const MANIFOLD_DIM: usize = 192;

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

// ── Manifold loader with progress for large files ────────────────────────────

fn load_manifold_with_progress(path: &str) -> Vec<Fact> {
    use std::io::Read;
    
    let metadata = std::fs::metadata(path);
    let file_size_mb = metadata.as_ref().map(|m| m.len() / 1_048_576).unwrap_or(0);
    
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };
    
    // For large files (>50MB), show progress
    if file_size_mb > 50 {
        println!("[FEEDER] Large manifold ({} MB), loading with progress...", file_size_mb);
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
                        print!("\r[FEEDER] Reading manifold: {} / {} MB", read_mb, file_size_mb);
                        std::io::stdout().flush().unwrap();
                    }
                }
                Err(e) => {
                    eprintln!("\n[WARN] Read error: {}", e);
                    break;
                }
            }
        }
        println!(); // newline
        
        print!("[FEEDER] Parsing JSON...");
        std::io::stdout().flush().unwrap();
        let result = serde_json::from_slice::<Vec<Fact>>(&buffer).unwrap_or_default();
        println!(" {} facts loaded", result.len());
        result
    } else {
        // Small file - quick load
        serde_json::from_reader(file).unwrap_or_default()
    }
}

// ── Common record that all dataset adapters produce ──────────────────────────

#[derive(Debug, Clone)]
struct Record {
    question: String,
    answer:   String,
}

// ── ONNX encoder (identical to main.rs) ─────────────────────────────────────

struct Encoder {
    session:   Mutex<Session>,
    tokenizer: Tokenizer,
}
static ENCODER: OnceLock<Encoder> = OnceLock::new();

fn get_encoder() -> &'static Encoder {
    ENCODER.get_or_init(|| {
        let model_path = std::env::var("GHOST_MODEL_PATH")
            .unwrap_or_else(|_| "model/model.onnx".to_string());
        let tok_path = std::env::var("GHOST_TOKENIZER_PATH")
            .unwrap_or_else(|_| "model/tokenizer.json".to_string());
        let session = Session::builder().unwrap()
            .commit_from_file(&model_path)
            .expect("Cannot load model. Ensure model/model.onnx exists.");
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
    let ids:  Vec<i64> = encoding.get_ids().iter().map(|&x| x as i64).collect();
    let mask: Vec<i64> = encoding.get_attention_mask().iter().map(|&x| x as i64).collect();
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

fn to_fact(r: &Record) -> Fact {
    let combined = format!("{} {}", r.question, r.answer);
    let encoded  = encode_text(&combined);
    Fact {
        question:  r.question.clone(),
        answer:    r.answer.clone(),
        vector_re: encoded.iter().map(|c| c.re).collect(),
        vector_im: encoded.iter().map(|c| c.im).collect(),
        stability: 1.0,
        is_dream:  false,
    }
}

// ── Dataset adapters ─────────────────────────────────────────────────────────
// To add a new dataset: implement one function that returns Vec<Record>.
// Register it in `parse_dataset()` below.

/// ConceptNet CSV (download: conceptnet-assertions-5.7.0.csv.gz, then gunzip)
/// Format: /a/[/r/Relation/,/c/en/word1/,/c/en/word2/]  /r/Relation  /c/en/word1  /c/en/word2  {json}
/// We only keep English-to-English edges.
fn parse_conceptnet(path: &Path) -> Vec<Record> {
    println!("[FEEDER] Parsing ConceptNet CSV...");
    let mut records = Vec::new();
    let file = File::open(path).expect("Cannot open file");
    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 5 { continue; }
        let rel    = cols[1];
        let start  = cols[2];
        let end    = cols[3];
        // English only
        if !start.contains("/c/en/") || !end.contains("/c/en/") { continue; }
        let start_word = start.split('/').filter(|s| !s.is_empty()).last().unwrap_or("").replace('_', " ");
        let end_word   = end.split('/').filter(|s| !s.is_empty()).last().unwrap_or("").replace('_', " ");
        let rel_name   = rel.split('/').last().unwrap_or("RelatedTo").to_string();
        if start_word.is_empty() || end_word.is_empty() { continue; }
        records.push(Record {
            question: format!("What does {} {} ?", start_word, rel_name),
            answer:   format!("{} {} {}", start_word, rel_name, end_word),
        });
    }
    println!("[FEEDER] ConceptNet: {} records parsed", records.len());
    records
}

/// SQuAD JSON (download: train-v2.0.json from rajpurkar/squad-explorer)
/// Format: nested JSON with paragraphs → qas → question + answers
fn parse_squad(path: &Path) -> Vec<Record> {
    println!("[FEEDER] Parsing SQuAD JSON...");
    let file   = File::open(path).expect("Cannot open file");
    let json: serde_json::Value = serde_json::from_reader(file).expect("Invalid JSON");
    let mut records = Vec::new();
    if let Some(data) = json["data"].as_array() {
        for article in data {
            if let Some(paragraphs) = article["paragraphs"].as_array() {
                for para in paragraphs {
                    if let Some(qas) = para["qas"].as_array() {
                        for qa in qas {
                            let q = qa["question"].as_str().unwrap_or("").trim().to_string();
                            // Take first non-empty answer
                            let a = qa["answers"].as_array()
                                .and_then(|arr| arr.first())
                                .and_then(|ans| ans["text"].as_str())
                                .unwrap_or("")
                                .trim()
                                .to_string();
                            if !q.is_empty() && !a.is_empty() {
                                records.push(Record { question: q, answer: a });
                            }
                        }
                    }
                }
            }
        }
    }
    println!("[FEEDER] SQuAD: {} records parsed", records.len());
    records
}

/// WordNet tab-separated: word\tpos\tdefinition
/// e.g. from nltk wordnet export or princeton wordnet flat files
fn parse_wordnet(path: &Path) -> Vec<Record> {
    println!("[FEEDER] Parsing WordNet TSV...");
    let mut records = Vec::new();
    let file = File::open(path).expect("Cannot open file");
    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();
        if line.starts_with('#') { continue; }
        let cols: Vec<&str> = line.splitn(3, '\t').collect();
        if cols.len() < 3 { continue; }
        let word = cols[0].trim().replace('_', " ");
        let def  = cols[2].trim().to_string();
        if word.is_empty() || def.is_empty() { continue; }
        records.push(Record {
            question: format!("What is {} ?", word),
            answer:   format!("{} is {}", word, def),
        });
    }
    println!("[FEEDER] WordNet: {} records parsed", records.len());
    records
}

/// Wikidata simple JSON: [{\"label\":\"...\",\"description\":\"...\"}]
/// Export via Wikidata Query Service as JSON
fn parse_wikidata(path: &Path) -> Vec<Record> {
    println!("[FEEDER] Parsing Wikidata JSON...");
    let file = File::open(path).expect("Cannot open file");
    let json: serde_json::Value = serde_json::from_reader(file).expect("Invalid JSON");
    let mut records = Vec::new();
    let items = json["results"]["bindings"].as_array()
        .or_else(|| json.as_array())
        .cloned()
        .unwrap_or_default();
    for item in items {
        // Handle SPARQL result format: {"label":{"value":"..."},"description":{"value":"..."}}
        let label = item["label"]["value"].as_str()
            .or_else(|| item["label"].as_str())
            .unwrap_or("").trim().to_string();
        let desc  = item["description"]["value"].as_str()
            .or_else(|| item["description"].as_str())
            .unwrap_or("").trim().to_string();
        if label.is_empty() || desc.is_empty() { continue; }
        records.push(Record {
            question: format!("What is {} ?", label),
            answer:   format!("{} is {}", label, desc),
        });
    }
    println!("[FEEDER] Wikidata: {} records parsed", records.len());
    records
}

/// Generic Q&A TSV/CSV: question\tanswer  or  question,answer
/// Works for any simple two-column delimited file
fn parse_qa(path: &Path) -> Vec<Record> {
    println!("[FEEDER] Parsing Q&A delimited file...");
    let mut records = Vec::new();
    let file = File::open(path).expect("Cannot open file");
    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();
        if line.starts_with('#') || line.trim().is_empty() { continue; }
        // Try tab first, then pipe, then comma
        let delim = if line.contains('\t') { '\t' }
                    else if line.contains('|') { '|' }
                    else { ',' };
        let cols: Vec<&str> = line.splitn(2, delim).collect();
        if cols.len() < 2 { continue; }
        let q = cols[0].trim().to_string();
        let a = cols[1].trim().to_string();
        if !q.is_empty() && !a.is_empty() {
            records.push(Record { question: q, answer: a });
        }
    }
    println!("[FEEDER] Q&A: {} records parsed", records.len());
    records
}

/// Auto-detect dataset format from file extension and content sniffing
fn parse_auto(path: &Path) -> Vec<Record> {
    println!("[FEEDER] Auto-detecting format for {:?}...", path);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    
    // Sniff first line for format hints
    let first_line = File::open(path).ok()
        .and_then(|f| io::BufReader::new(f).lines().next())
        .and_then(|l| l.ok())
        .unwrap_or_default();

    let format = if ext == "json" || first_line.trim_start().starts_with('{') || first_line.trim_start().starts_with('[') {
        // Distinguish SQuAD vs Wikidata by checking JSON keys
        let content_start = {
            let f = File::open(path).unwrap();
            let mut buf = vec![0u8; 512];
            use std::io::Read;
            let n = io::BufReader::new(f).read(&mut buf).unwrap_or(0);
            String::from_utf8_lossy(&buf[..n]).to_string()
        };
        if content_start.contains("\"paragraphs\"") || content_start.contains("\"qas\"") {
            "squad"
        } else if content_start.contains("\"results\"") || content_start.contains("\"bindings\"") {
            "wikidata"
        } else {
            "wikidata" // default JSON fallback
        }
    } else if first_line.contains("/c/en/") || first_line.starts_with("/a/") {
        "conceptnet"
    } else if ext == "tsv" || first_line.contains('\t') {
        // Distinguish WordNet vs Q&A by column count
        if first_line.split('\t').count() >= 3 { "wordnet" } else { "qa" }
    } else {
        "qa" // default: treat as simple Q&A
    };

    println!("[FEEDER] Detected format: {}", format);
    parse_dataset(format, path)
}

/// Route to the correct parser — add new datasets here
fn parse_dataset(name: &str, path: &Path) -> Vec<Record> {
    match name {
        "conceptnet"            => parse_conceptnet(path),
        "squad"                 => parse_squad(path),
        "wordnet"               => parse_wordnet(path),
        "wikidata"              => parse_wikidata(path),
        "qa" | "tsv" | "csv"   => parse_qa(path),
        "auto"                  => parse_auto(path),
        other => {
            eprintln!("[FEEDER] Unknown dataset '{}'. Available: conceptnet, squad, wordnet, wikidata, qa, auto", other);
            std::process::exit(1);
        }
    }
}

// ── Deduplication ─────────────────────────────────────────────────────────────

fn is_duplicate(answer: &str, existing: &[Fact]) -> bool {
    let a = answer.to_lowercase();
    existing.iter().any(|f| f.answer.to_lowercase() == a)
}

// ── Main ──────────────────────────────────────────────────────────────────────

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Simple arg parsing (avoids clap dependency)
    let mut dataset = "auto".to_string();
    let mut file    = String::new();
    let mut limit   = usize::MAX;
    let mut batch   = 500usize;
    let mut dry_run = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--dataset" | "-d" => { i += 1; dataset = args[i].clone(); }
            "--file"    | "-f" => { i += 1; file    = args[i].clone(); }
            "--limit"   | "-l" => { i += 1; limit   = args[i].parse().unwrap_or(usize::MAX); }
            "--batch"   | "-b" => { i += 1; batch   = args[i].parse().unwrap_or(500); }
            "--dry-run"        => { dry_run = true; }
            "--help"    | "-h" => {
                println!("Usage: feeder --dataset <name> --file <path> [--limit N] [--batch N] [--dry-run]");
                println!("Datasets: conceptnet, squad, wordnet, wikidata, qa, auto");
                return;
            }
            _ => {}
        }
        i += 1;
    }

    if file.is_empty() {
        eprintln!("[FEEDER] Error: --file <path> is required");
        std::process::exit(1);
    }

    let path = PathBuf::from(&file);
    if !path.exists() {
        eprintln!("[FEEDER] File not found: {}", file);
        std::process::exit(1);
    }

    // Parse dataset into records
    let all_records = parse_dataset(&dataset, &path);
    let records: Vec<Record> = all_records.into_iter().take(limit).collect();
    println!("[FEEDER] {} records to process (limit: {})", records.len(),
        if limit == usize::MAX { "none".to_string() } else { limit.to_string() });

    if dry_run {
        println!("[FEEDER] Dry run — first 5 records:");
        for r in records.iter().take(5) {
            println!("  Q: {}", r.question);
            println!("  A: {}", r.answer);
        }
        return;
    }

    // Load existing manifold (with progress for large files)
    let manifold_path = "manifold.json";
    let mut knowledge_base = load_manifold_with_progress(manifold_path);
    println!("[FEEDER] Existing manifold: {} facts", knowledge_base.len());

    // Load encoder
    println!("[FEEDER] Loading model...");
    let _ = encode_text("warmup");
    println!("[FEEDER] Model ready.");

    // Encode and insert
    let mut added   = 0usize;
    let mut skipped = 0usize;
    let total = records.len();

    for (idx, record) in records.iter().enumerate() {
        // Progress
        if idx % 10 == 0 {
            print!("\r[FEEDER] {}/{} | added: {} skipped: {}    ", idx, total, added, skipped);
            io::stdout().flush().unwrap();
        }

        // Skip duplicates
        if is_duplicate(&record.answer, &knowledge_base) {
            skipped += 1;
            continue;
        }

        // Skip very short or very long entries
        if record.answer.len() < 5 || record.answer.len() > 500 { skipped += 1; continue; }
        if record.question.len() < 3 { skipped += 1; continue; }

        knowledge_base.push(to_fact(record));
        added += 1;

        // Save in batches to avoid losing progress
        if added % batch == 0 {
            let f = File::create(manifold_path).unwrap();
            serde_json::to_writer(&f, &knowledge_base).unwrap();
            println!("\n[FEEDER] Checkpoint: {} facts saved", knowledge_base.len());
        }
    }

    // Final save
    let f = File::create(manifold_path).unwrap();
    serde_json::to_writer_pretty(&f, &knowledge_base).unwrap();

    println!("\n[FEEDER] Done.");
    println!("[FEEDER] Added:   {}", added);
    println!("[FEEDER] Skipped: {}", skipped);
    println!("[FEEDER] Total facts in manifold: {}", knowledge_base.len());
}
