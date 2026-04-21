//! feeder.rs — Bulk dataset importer for Ghost Resonance
//!
//! Place in src/feeder.rs, add to Cargo.toml:
//!   [[bin]]
//!   name = "feeder"
//!   path = "src/feeder.rs"
//!
//! Usage:
//!   feeder --dataset conceptnet --file assertions.csv --limit 100000
//!   feeder --dataset squad     --file squad.json
//!   feeder --dataset wordnet   --file wordnet.tsv
//!   feeder --dataset wikidata  --file wikidata.json
//!   feeder --dataset qa        --file custom.tsv
//!   feeder --dataset auto      --file anything.*
//!   feeder --dataset conceptnet --file assertions.csv --dry-run --limit 20

use num_complex::Complex64;
use ndarray::{Array1, Array2};

use std::fs::File;
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use serde::{Serialize, Deserialize};
use ort::session::Session;
use ort::value::Tensor;
use ort::inputs;
use tokenizers::Tokenizer;
use std::sync::{Mutex, OnceLock};

// ── Manifold types (must match main.rs exactly) ───────────────────────────────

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

// ── Common intermediate record ────────────────────────────────────────────────

#[derive(Debug, Clone)]
struct Record {
    question: String,
    answer:   String,
}

// ── ONNX encoder ─────────────────────────────────────────────────────────────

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
    let ids:      Vec<i64> = encoding.get_ids().iter().map(|&x| x as i64).collect();
    let mask:     Vec<i64> = encoding.get_attention_mask().iter().map(|&x| x as i64).collect();
    let type_ids: Vec<i64> = encoding.get_type_ids().iter().map(|&x| x as i64).collect();
    let seq_len = ids.len();
    let ids_t  = Tensor::from_array(Array2::from_shape_vec((1, seq_len), ids).unwrap()).unwrap();
    let mask_t = Tensor::from_array(Array2::from_shape_vec((1, seq_len), mask.clone()).unwrap()).unwrap();
    let tid_t  = Tensor::from_array(Array2::from_shape_vec((1, seq_len), type_ids).unwrap()).unwrap();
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

// ── Dataset adapters ──────────────────────────────────────────────────────────

/// ConceptNet 5.7 assertions CSV (assertions.csv, ~10GB)
///
/// Pre-filter strategy — we keep a row only if ALL of:
///   1. Both nodes are English (/c/en/)
///   2. Relation is in our high-value whitelist
///   3. Neither word contains a slash after stripping the prefix (no sub-senses)
///   4. Both words are 2–40 chars, no digits
///   5. Surface text exists (col 4 metadata contains "surfaceText")
///
/// This typically cuts 34M rows down to ~800K-1.5M high-quality English facts.
/// That's still a lot — use --limit to control how many you encode.
fn parse_conceptnet(path: &Path, limit: usize, verbose: bool) -> Vec<Record> {
    // Relations that produce meaningful natural-language statements
    let good_relations: std::collections::HashSet<&str> = [
        "IsA", "HasA", "UsedFor", "CapableOf", "Causes", "CausesDesire",
        "HasProperty", "HasSubevent", "HasFirstSubevent", "HasLastSubevent",
        "HasPrerequisite", "MotivatedByGoal", "ObstructedBy", "Desires",
        "CreatedBy", "PartOf", "MadeOf", "ReceivesAction", "AtLocation",
        "LocatedNear", "DefinedAs", "MannerOf", "SimilarTo", "Antonym",
        "DerivedFrom", "FormOf", "Synonym",
    ].iter().copied().collect();

    println!("[FEEDER] Scanning ConceptNet CSV (this is a big file, filtering on-the-fly)...");

    let file = File::open(path).expect("Cannot open assertions.csv");
    let reader = io::BufReader::with_capacity(4 * 1024 * 1024, file); // 4MB buffer

    let mut records   = Vec::new();
    let mut line_count = 0u64;
    let mut kept      = 0u64;
    let mut rejected  = 0u64;

    for line in reader.lines() {
        let line = match line { Ok(l) => l, Err(_) => continue };
        line_count += 1;

        if line_count % 1_000_000 == 0 {
            print!("\r[FEEDER] Scanned {}M lines | kept {} | rejected {}    ",
                line_count / 1_000_000, kept, rejected);
            io::stdout().flush().unwrap();
        }

        if records.len() >= limit { break; }

        let cols: Vec<&str> = line.splitn(5, '\t').collect();
        if cols.len() < 5 { rejected += 1; continue; }

        let rel   = cols[1]; // e.g. /r/IsA
        let start = cols[2]; // e.g. /c/en/dog
        let end   = cols[3]; // e.g. /c/en/animal
        let meta  = cols[4]; // JSON metadata

        // English only
        if !start.starts_with("/c/en/") || !end.starts_with("/c/en/") {
            rejected += 1; continue;
        }

        // Relation whitelist
        let rel_name = rel.trim_start_matches("/r/");
        if !good_relations.contains(rel_name) { rejected += 1; continue; }

        // Extract word — take only the first path segment after /c/en/
        let start_word = start[6..].split('/').next().unwrap_or("").replace('_', " ");
        let end_word   = end[6..].split('/').next().unwrap_or("").replace('_', " ");

        // Quality filters
        let word_ok = |w: &str| -> bool {
            let l = w.len();
            l >= 2 && l <= 40 && !w.chars().any(|c| c.is_ascii_digit())
        };
        if !word_ok(&start_word) || !word_ok(&end_word) { rejected += 1; continue; }
        if start_word == end_word { rejected += 1; continue; }

        // Prefer rows that have a natural-language surface text
        let has_surface = meta.contains("surfaceText") && !meta.contains("\"surfaceText\": null");

        // Build a natural-language statement
        let answer = if has_surface {
            // Extract surfaceText value: "surfaceText": "[[dog]] is a type of [[animal]]"
            if let Some(i) = meta.find("\"surfaceText\": \"") {
                let rest = &meta[i + 16..];
                if let Some(j) = rest.find('"') {
                    // Strip [[...]] markers
                    rest[..j].replace("[[", "").replace("]]", "")
                } else {
                    format!("{} {} {}", start_word, rel_name, end_word)
                }
            } else {
                format!("{} {} {}", start_word, rel_name, end_word)
            }
        } else {
            format!("{} {} {}", start_word, rel_name, end_word)
        };

        if answer.len() < 5 || answer.len() > 300 { rejected += 1; continue; }

        if verbose {
            println!("  Q: What does {} {} ?", start_word, rel_name);
            println!("  A: {}", answer);
        }

        records.push(Record {
            question: format!("What does {} {} ?", start_word, rel_name),
            answer,
        });
        kept += 1;
    }

    println!("\n[FEEDER] ConceptNet scan complete: {} lines, {} kept, {} rejected",
        line_count, kept, rejected);
    records
}

/// SQuAD JSON
fn parse_squad(path: &Path, limit: usize, verbose: bool) -> Vec<Record> {
    println!("[FEEDER] Parsing SQuAD JSON...");
    let file = File::open(path).expect("Cannot open file");
    let json: serde_json::Value = serde_json::from_reader(file).expect("Invalid JSON");
    let mut records = Vec::new();
    if let Some(data) = json["data"].as_array() {
        'outer: for article in data {
            if let Some(paragraphs) = article["paragraphs"].as_array() {
                for para in paragraphs {
                    if let Some(qas) = para["qas"].as_array() {
                        for qa in qas {
                            if records.len() >= limit { break 'outer; }
                            let q = qa["question"].as_str().unwrap_or("").trim().to_string();
                            let a = qa["answers"].as_array()
                                .and_then(|arr| arr.first())
                                .and_then(|ans| ans["text"].as_str())
                                .unwrap_or("").trim().to_string();
                            if q.is_empty() || a.is_empty() || a.len() < 3 { continue; }
                            if verbose { println!("  Q: {}\n  A: {}", q, a); }
                            records.push(Record { question: q, answer: a });
                        }
                    }
                }
            }
        }
    }
    println!("[FEEDER] SQuAD: {} records", records.len());
    records
}

/// WordNet TSV: word\tpos\tdefinition
fn parse_wordnet(path: &Path, limit: usize, verbose: bool) -> Vec<Record> {
    println!("[FEEDER] Parsing WordNet TSV...");
    let mut records = Vec::new();
    let file = File::open(path).expect("Cannot open file");
    for line in io::BufReader::new(file).lines() {
        if records.len() >= limit { break; }
        let line = line.unwrap();
        if line.starts_with('#') { continue; }
        let cols: Vec<&str> = line.splitn(3, '\t').collect();
        if cols.len() < 3 { continue; }
        let word = cols[0].trim().replace('_', " ");
        let def  = cols[2].trim().to_string();
        if word.is_empty() || def.len() < 5 { continue; }
        if verbose { println!("  Q: What is {} ?\n  A: {} is {}", word, word, def); }
        records.push(Record {
            question: format!("What is {} ?", word),
            answer:   format!("{} is {}", word, def),
        });
    }
    println!("[FEEDER] WordNet: {} records", records.len());
    records
}

/// Wikidata SPARQL JSON export
fn parse_wikidata(path: &Path, limit: usize, verbose: bool) -> Vec<Record> {
    println!("[FEEDER] Parsing Wikidata JSON...");
    let file = File::open(path).expect("Cannot open file");
    let json: serde_json::Value = serde_json::from_reader(file).expect("Invalid JSON");
    let mut records = Vec::new();
    let items = json["results"]["bindings"].as_array()
        .or_else(|| json.as_array()).cloned().unwrap_or_default();
    for item in items {
        if records.len() >= limit { break; }
        let label = item["label"]["value"].as_str()
            .or_else(|| item["label"].as_str()).unwrap_or("").trim().to_string();
        let desc  = item["description"]["value"].as_str()
            .or_else(|| item["description"].as_str()).unwrap_or("").trim().to_string();
        if label.is_empty() || desc.len() < 5 { continue; }
        if verbose { println!("  Q: What is {} ?\n  A: {} is {}", label, label, desc); }
        records.push(Record {
            question: format!("What is {} ?", label),
            answer:   format!("{} is {}", label, desc),
        });
    }
    println!("[FEEDER] Wikidata: {} records", records.len());
    records
}

/// Generic Q&A: two-column TSV, CSV, or pipe-delimited
fn parse_qa(path: &Path, limit: usize, verbose: bool) -> Vec<Record> {
    println!("[FEEDER] Parsing Q&A file...");
    let mut records = Vec::new();
    let file = File::open(path).expect("Cannot open file");
    for line in io::BufReader::new(file).lines() {
        if records.len() >= limit { break; }
        let line = line.unwrap();
        if line.starts_with('#') || line.trim().is_empty() { continue; }
        let delim = if line.contains('\t') { '\t' }
                    else if line.contains('|') { '|' }
                    else { ',' };
        let cols: Vec<&str> = line.splitn(2, delim).collect();
        if cols.len() < 2 { continue; }
        let q = cols[0].trim().to_string();
        let a = cols[1].trim().to_string();
        if q.is_empty() || a.len() < 3 { continue; }
        if verbose { println!("  Q: {}\n  A: {}", q, a); }
        records.push(Record { question: q, answer: a });
    }
    println!("[FEEDER] Q&A: {} records", records.len());
    records
}

/// Auto-detect format from extension and content
fn parse_auto(path: &Path, limit: usize, verbose: bool) -> Vec<Record> {
    println!("[FEEDER] Auto-detecting format...");
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();

    // Sniff first 512 bytes
    let mut buf = vec![0u8; 512];
    let sniff = File::open(path).ok()
        .and_then(|mut f| { let n = f.read(&mut buf).ok()?; Some(n) })
        .unwrap_or(0);
    let head = String::from_utf8_lossy(&buf[..sniff]).to_string();

    let fmt = if ext == "json" || head.trim_start().starts_with('{') || head.trim_start().starts_with('[') {
        if head.contains("\"paragraphs\"") || head.contains("\"qas\"") { "squad" }
        else { "wikidata" }
    } else if head.contains("/c/en/") || head.starts_with("/a/") {
        "conceptnet"
    } else if ext == "tsv" || (head.contains('\t') && head.split('\t').count() >= 3) {
        "wordnet"
    } else {
        "qa"
    };

    println!("[FEEDER] Detected: {}", fmt);
    parse_dataset(fmt, path, limit, verbose)
}

/// Central router — add new datasets here
fn parse_dataset(name: &str, path: &Path, limit: usize, verbose: bool) -> Vec<Record> {
    match name {
        "conceptnet"          => parse_conceptnet(path, limit, verbose),
        "squad"               => parse_squad(path, limit, verbose),
        "wordnet"             => parse_wordnet(path, limit, verbose),
        "wikidata"            => parse_wikidata(path, limit, verbose),
        "qa" | "tsv" | "csv" => parse_qa(path, limit, verbose),
        "auto"                => parse_auto(path, limit, verbose),
        other => {
            eprintln!("[FEEDER] Unknown dataset '{}'. Use: conceptnet, squad, wordnet, wikidata, qa, auto", other);
            std::process::exit(1);
        }
    }
}

// ── Main ──────────────────────────────────────────────────────────────────────

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let mut dataset = "auto".to_string();
    let mut file    = String::new();
    let mut limit   = 100_000usize;
    let mut batch   = 500usize;
    let mut dry_run = false;
    let mut verbose = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--dataset" | "-d" => { i += 1; dataset = args[i].clone(); }
            "--file"    | "-f" => { i += 1; file    = args[i].clone(); }
            "--limit"   | "-l" => { i += 1; limit   = args[i].parse().expect("limit must be a number"); }
            "--batch"   | "-b" => { i += 1; batch   = args[i].parse().unwrap_or(500); }
            "--dry-run"        => { dry_run = true; }
            "--verbose" | "-v" => { verbose = true; }
            "--help"    | "-h" => {
                println!("feeder — Ghost Resonance dataset importer");
                println!();
                println!("Usage:");
                println!("  feeder --dataset <name> --file <path> [options]");
                println!();
                println!("Datasets:  conceptnet, squad, wordnet, wikidata, qa, auto");
                println!();
                println!("Options:");
                println!("  --limit  N    Max records to encode (default: 100000)");
                println!("  --batch  N    Save checkpoint every N records (default: 500)");
                println!("  --dry-run     Parse and preview only, no encoding");
                println!("  --verbose     Print each record as it's parsed");
                println!();
                println!("Examples:");
                println!("  feeder --dataset conceptnet --file assertions.csv --limit 50000");
                println!("  feeder --dataset squad --file train-v2.0.json --limit 20000");
                println!("  feeder --file mydata.tsv --dry-run");
                return;
            }
            _ => { eprintln!("[FEEDER] Unknown arg: {}", args[i]); }
        }
        i += 1;
    }

    if file.is_empty() {
        eprintln!("[FEEDER] Error: --file <path> required. Run with --help for usage.");
        std::process::exit(1);
    }

    let path = PathBuf::from(&file);
    if !path.exists() {
        eprintln!("[FEEDER] File not found: {}", file);
        std::process::exit(1);
    }

    println!("[FEEDER] Dataset:  {}", dataset);
    println!("[FEEDER] File:     {}", file);
    println!("[FEEDER] Limit:    {}", limit);
    println!("[FEEDER] Dry run:  {}", dry_run);
    println!();

    // Parse (fast — no encoding yet)
    let records = parse_dataset(&dataset, &path, limit, verbose || dry_run);

    if dry_run {
        println!("\n[FEEDER] Dry run complete. {} records would be encoded.", records.len());
        println!("[FEEDER] Re-run without --dry-run to encode and write to manifold.json");
        return;
    }

    if records.is_empty() {
        println!("[FEEDER] No records parsed. Check your file and dataset format.");
        return;
    }

    // Load existing manifold (with progress for large files)
    let manifold_path = "manifold.json";
    let mut knowledge_base = load_manifold_with_progress(manifold_path);
    println!("[FEEDER] Existing manifold: {} facts", knowledge_base.len());

    // Build answer dedup set
    let existing_answers: std::collections::HashSet<String> = knowledge_base.iter()
        .map(|f| f.answer.to_lowercase()).collect();

    // Load encoder
    println!("[FEEDER] Loading MiniLM model...");
    let _ = encode_text("warmup");
    println!("[FEEDER] Model ready. Encoding {} records...\n", records.len());

    let total   = records.len();
    let mut added   = 0usize;
    let mut skipped = 0usize;
    let mut seen_answers = existing_answers;
    let start_time = std::time::Instant::now();

    for (idx, record) in records.iter().enumerate() {
        // Progress with ETA
        if idx % 10 == 0 && idx > 0 {
            let elapsed = start_time.elapsed().as_secs_f32();
            let rate    = idx as f32 / elapsed;
            let remaining = ((total - idx) as f32 / rate) as u64;
            print!("\r[FEEDER] {}/{} | +{} added | ETA: {}s    ",
                idx, total, added, remaining);
            io::stdout().flush().unwrap();
        }

        // Dedup
        let key = record.answer.to_lowercase();
        if seen_answers.contains(&key) { skipped += 1; continue; }

        // Quality gate
        if record.answer.len() < 5 || record.answer.len() > 400 { skipped += 1; continue; }
        if record.question.len() < 3 { skipped += 1; continue; }

        seen_answers.insert(key);
        knowledge_base.push(to_fact(record));
        added += 1;

        // Checkpoint save
        if added % batch == 0 {
            let f = File::create(manifold_path).unwrap();
            serde_json::to_writer(&f, &knowledge_base).unwrap();
            println!("\n[FEEDER] Checkpoint: {} total facts saved", knowledge_base.len());
        }
    }

    // Final save (pretty for compatibility with ghost binary)
    println!("\n[FEEDER] Writing final manifold...");
    let f = File::create(manifold_path).unwrap();
    serde_json::to_writer_pretty(&f, &knowledge_base).unwrap();

    let elapsed = start_time.elapsed();
    println!("[FEEDER] Done in {:.1}s", elapsed.as_secs_f32());
    println!("[FEEDER] Added:         {}", added);
    println!("[FEEDER] Skipped:       {}", skipped);
    println!("[FEEDER] Total in manifold: {}", knowledge_base.len());
    println!("[FEEDER] Encode rate:   {:.1} facts/sec", added as f32 / elapsed.as_secs_f32());
}
