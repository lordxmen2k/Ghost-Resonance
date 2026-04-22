# Setup Guide

This guide covers setting up Ghost AI on your system.

## Prerequisites

- **Rust** 1.70 or later: [Install Rust](https://rustup.rs/)
- **Git** (for cloning)
- **~500MB disk space** (for model files and build artifacts)

## Quick Setup (Windows)

### 1. Clone the Repository

```bash
git clone <repository-url>
cd "Ghost AI"
```

### 2. ONNX Runtime Setup (Critical!)

**⚠️ IMPORTANT**: The `ort` crate v2.0.0-rc.12 requires **ONNX Runtime 1.24+**.

#### Option A: Pre-downloaded DLL (Included)

The correct `onnxruntime.dll` (v1.24.2) should already be in the project root.

#### Option B: Manual Download

If you need to re-download:

```powershell
# Download ONNX Runtime 1.24.2
$url = "https://github.com/microsoft/onnxruntime/releases/download/v1.24.2/onnxruntime-win-x64-1.24.2.zip"
Invoke-WebRequest -Uri $url -OutFile "onnxruntime.zip"

# Extract and copy DLL
Expand-Archive -Path "onnxruntime.zip" -DestinationPath "onnxruntime"
Copy-Item "onnxruntime/onnxruntime-win-x64-1.24.2/lib/onnxruntime.dll" "."
```

### 3. Build the Project

```bash
cargo build --release
```

### 4. Copy DLL to Output Directory

```powershell
# Required for the executable to find the DLL
Copy-Item -Path ".\onnxruntime.dll" -Destination ".\target\release\onnxruntime.dll"
```

### 5. Run

```powershell
# Copy ONNX Runtime DLL to output directory
Copy-Item -Path ".\onnxruntime.dll" -Destination ".\target\release\onnxruntime.dll"

# Run the main GHOST interface
.\target\release\ghost.exe

# Or use cargo
$env:ORT_DYLIB_PATH = ".\onnxruntime.dll"
cargo run --release --bin ghost
```

## Platform-Specific Setup

### Windows

1. Install Visual Studio Build Tools or Visual Studio 2022
2. Ensure you have the **MSVC v143** or later toolchain
3. Use PowerShell or Command Prompt (not WSL for native Windows builds)

### Linux

```bash
# Install ONNX Runtime development libraries
# Ubuntu/Debian
sudo apt-get install libonnxruntime-dev

# Or download manually:
wget https://github.com/microsoft/onnxruntime/releases/download/v1.24.2/onnxruntime-linux-x64-1.24.2.tgz
tar -xzf onnxruntime-linux-x64-1.24.2.tgz
sudo cp onnxruntime-linux-x64-1.24.2/lib/libonnxruntime.so* /usr/local/lib/
sudo ldconfig
```

### macOS

```bash
# Using Homebrew
brew install onnxruntime

# Or download manually:
wget https://github.com/microsoft/onnxruntime/releases/download/v1.24.2/onnxruntime-osx-x86_64-1.24.2.tgz
tar -xzf onnxruntime-osx-x86_64-1.24.2.tgz
sudo cp onnxruntime-osx-x86_64-1.24.2/lib/libonnxruntime.*.dylib /usr/local/lib/
```

## Model Setup

The model files download automatically on first run:

| File | Size | Source |
|------|------|--------|
| `model/model.onnx` | ~90MB | sentence-transformers/all-MiniLM-L6-v2 |
| `model/tokenizer.json` | ~460KB | sentence-transformers/all-MiniLM-L6-v2 |

To pre-download manually:

```powershell
mkdir model

# Download model
Invoke-WebRequest `
  -Uri "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/onnx/model.onnx" `
  -OutFile "model/model.onnx"

# Download tokenizer
Invoke-WebRequest `
  -Uri "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/tokenizer.json" `
  -OutFile "model/tokenizer.json"
```

## Troubleshooting

### "Failed to create session builder" or hanging at startup

**Cause**: Wrong ONNX Runtime version

**Solution**: Ensure you're using ONNX Runtime **1.24.x** with ort 2.0.0-rc.12:

| ort crate | Required ONNX Runtime |
|-----------|----------------------|
| 2.0.0-rc.12 | 1.24+ |
| 1.16.x | 1.16.x |
| 1.13.x | 1.13.x |

Download the correct version from: https://github.com/microsoft/onnxruntime/releases

### "onnxruntime.dll not found"

**Solution**: Ensure the DLL is in one of these locations:
- Same directory as the executable
- System PATH
- Specified via `ORT_DYLIB_PATH` environment variable

### Linker errors (Windows)

**Cause**: Static/dynamic runtime library mismatch

**Solution**: Use `load-dynamic` feature (already configured in Cargo.toml) instead of `download-binaries`.

### Model download fails

**Cause**: Network issues or firewall blocking HuggingFace

**Solution**: Download manually (see Model Setup above)

### "Cannot open model" error

**Cause**: Corrupted model files

**Solution**: Delete `model/` directory and restart - files will re-download

## Environment Variables

| Variable | Description | Example |
|----------|-------------|---------|
| `ORT_DYLIB_PATH` | Path to onnxruntime.dll | `.\onnxruntime.dll` |
| `ORT_LIB_LOCATION` | Path to ONNX Runtime (build-time) | `C:\onnxruntime-win-x64-1.24.2` |
| `RUST_BACKTRACE` | Enable Rust stack traces | `1` or `full` |

## The Feeder Setup

The `feeder` binary shares the same ONNX Runtime requirements as the main `ghost` binary.

### Downloading Datasets

#### ConceptNet (Recommended for General Knowledge)

**Direct Link:** `https://s3.amazonaws.com/conceptnet/downloads/2019/edges/conceptnet-assertions-5.7.0.csv.gz`

```powershell
# Create data directory
mkdir data

# Download ConceptNet (~500MB gzipped, ~1.2GB uncompressed)
curl -L -o "data\conceptnet.csv.gz" "https://s3.amazonaws.com/conceptnet/downloads/2019/edges/conceptnet-assertions-5.7.0.csv.gz"

# Extract using Python (Windows doesn't have gunzip)
python -c "import gzip,shutil;shutil.copyfileobj(gzip.open('data\conceptnet.csv.gz','rb'),open('data\conceptnet.csv','wb'))"
# Or use 7-Zip: right-click the .gz file → 7-Zip → Extract Here
```

**Important:** The raw ConceptNet contains **34 million rows**. The dedicated `feeder_conceptnet` tool pre-filters aggressively before encoding.

### Using the ConceptNet Feeder

The `feeder_conceptnet` binary is optimized specifically for ConceptNet with aggressive pre-filtering:

```powershell
# STEP 1: Dry-run to see filtering results (fast, no encoding)
.\target\release\feeder_conceptnet.exe --file data\conceptnet-assertions-5.7.0.csv --limit 100000 --dry-run

# Output shows:
# [FILTER] Pre-filtering: 34000000 rows -> 850000 valid English facts (~2.5% retained)

# STEP 2: Encode in batches (start small! 50K ≈ 20-40 mins on CPU)
.\target\release\feeder_conceptnet.exe --file data\conceptnet-assertions-5.7.0.csv --limit 50000

# STEP 3: Add more later (automatically deduplicates against manifold.json)
.\target\release\feeder_conceptnet.exe --file data\conceptnet-assertions-5.7.0.csv --limit 100000
```

### Pre-Filtering Explained

Before encoding, the tool rejects:

1. **Non-English nodes** - `/c/en/` prefix required
2. **Non-whitelisted relations** - Only 27 semantically useful relations:
   - IsA, UsedFor, Causes, HasProperty, CapableOf
   - HasA, MadeOf, PartOf, AtLocation, LocatedNear
   - Synonym, Antonym, DerivedFrom, FormOf
   - RelatedTo, SimilarTo, EtymologicallyRelatedTo
   - And 9 more...
3. **Low-quality text**:
   - Words with digits removed
   - Sub-sense paths removed (`/c/en/dog/n` → `dog`)
   - Length outside 2-40 characters rejected
4. **Self-referential edges** - Start == End

**Result:** 34M rows → ~800K-1.5M quality English facts (~60% of assertions filtered by relation whitelist alone)

### Feeder Output Example

```
[SYSTEM] GHOST ConceptNet Feeder v4.5.0
[SYSTEM] Loading encoder...
[SYSTEM] Parsing conceptnet-assertions-5.7.0.csv...
[FILTER] English filter: 34000000 rows -> 12000000 English rows
[FILTER] Relation whitelist: 12000000 -> 4800000 rows (27 relations)
[FILTER] Quality filter: 4800000 -> 850000 valid facts
[SYSTEM] Will process 50000 of 850000 available facts
[SYSTEM] Encoding vectors (~25 facts/sec)...
[PROGRESS] 5000/50000 (10%) - ETA 33m 20s
[CHECKPOINT] Saved checkpoint at 500 records
...
[SYSTEM] Encoded 50000 vectors in 1985.2s
[SYSTEM] Saving to manifold.json...
[SYSTEM] Saved. Manifold now contains 50142 facts.
```

### Performance Expectations

MiniLM encoding speed: **20-50 facts/second** on typical CPU

| Batch Size | Time (CPU) | Memory | Best For |
|------------|-----------|--------|----------|
| 1,000 | ~1-2 min | ~600 MB | Testing setup |
| 10,000 | ~10-20 min | ~800 MB | Small experiments |
| 50,000 | ~20-40 min | ~1.2 GB | Medium datasets |
| 100,000 | ~40-80 min | ~1.8 GB | Large imports |

**Checkpoint System:**
- Saves every 500 records
- Safe to interrupt (Ctrl+C)
- Resume by running again (automatic deduplication)

### Continuous Feeding While Autonomous Runs

The `autonomous` process was designed for **continuous knowledge ingestion**. You don't need to stop the Ghost to feed it new data - it automatically detects and merges new facts while maintaining its dream layer.

#### How the Merge Works

```rust
// autonomous.rs - runs every 15 seconds
if last_manifold_reload.elapsed() > Duration::from_secs(15) {
    let fresh = load_manifold(&manifold_path);
    if fresh.len() != kb.len() {
        // Keep our dreams, add new real facts
        let our_dreams: Vec<Fact> = kb.iter()
            .filter(|f| f.is_dream).cloned().collect();
        kb = fresh;  // Replace with fresh manifold
        // Re-add dreams that aren't duplicates
        for dream in our_dreams {
            if !existing_answers.contains(&dream.answer.to_lowercase()) {
                kb.push(dream);
            }
        }
        println!("\n[AUTONOMOUS] Manifold updated: {} facts", kb.len());
    }
}
```

**Key Behaviors:**
| Feature | Description |
|---------|-------------|
| **15-second polling** | Checks for new data every 15 seconds |
| **Dream preservation** | Autonomous dreams (synthetic thoughts) are never lost |
| **Deduplication** | Prevents duplicate entries (case-insensitive) |
| **Atomic awareness** | Prints merge confirmation to console |
| **No state reset** | Consciousness cycle continues uninterrupted |

#### Practical Chunked Feeding Example

For a 1M-row dataset split into 100K chunks:

```powershell
# Prerequisites: Split your large CSV into chunks
# Using Python: pandas read_csv with chunksize, or simple split

# Terminal 1: Start autonomous thinking
$env:ORT_DYLIB_PATH = ".\onnxruntime.dll"
.\target\release\autonomous.exe --speed 2.0

# Terminal 2: Continuous feeding script
$chunks = 1..10 | ForEach-Object { "conceptnet_chunk_$_.csv" }

foreach ($chunk in $chunks) {
    Write-Host "`n=== Feeding $chunk ===" -ForegroundColor Cyan
    
    # Encode and add to manifold
    .\target\release\feeder_conceptnet.exe --file $chunk --limit 100000
    
    # Wait for autonomous to detect and merge
    Write-Host "Waiting for merge (15s)..." -ForegroundColor Yellow
    Start-Sleep -Seconds 20
    
    # Check consciousness.json for new thoughts about the data
    $thoughts = (Get-Content consciousness.json | ConvertFrom-Json).thoughts.Count
    Write-Host "Total thoughts recorded: $thoughts" -ForegroundColor Green
}
```

**What You'll See:**

In the autonomous terminal:
```
[AUTONOMOUS] Manifold updated: 52340 facts    # Before feed
...
[AUTONOMOUS] Manifold updated: 62340 facts    # After segment 1
...
[AUTONOMOUS] Manifold updated: 72340 facts    # After segment 2
```

The Ghost continues its consciousness cycle seamlessly - dreaming about the new facts, reflecting on them, and integrating them into its existing worldview.

#### Safety Considerations

**Concurrent Write Safety:**
- Feeder and Autonomous both write to `manifold.json`
- Autonomous saves every 30 seconds; feeder saves after each batch
- Worst case: 30 seconds of dream synthesis lost (data remains consistent)
- Atomic temp-file + rename pattern prevents corruption

**Memory Management:**
- 100K facts ≈ 300-400MB memory
- Continuous feeding doesn't cause unbounded growth (consolidation removes weak nodes)
- Dreams decay faster (0.92x vs 0.98x) keeping the dream layer manageable

**Recommended Chunk Sizes:**
| Chunk Size | Time to Encode | Best For |
|------------|---------------|----------|
| 10K | ~5-10 min | Testing the pipeline |
| 50K | ~20-40 min | Steady growth |
| 100K | ~40-80 min | Large-scale ingestion |
| 500K+ | ~3-6 hours | Overnight batch (pause autonomous first) |

**When to Pause Autonomous:**
- For chunks >500K facts, consider pausing to avoid write conflicts
- Press Ctrl+C to stop, feed, then restart
- The consciousness log preserves cycle count and state across restarts

**Recommended Workflow:**
1. Start with `--limit 1000` to test
2. Use `--dry-run` to preview filtering results
3. Run overnight for >50K batches
4. Build manifold incrementally over multiple runs

## Autonomous Consciousness Setup

The `autonomous` binary runs continuously in the background, cycling through **six consciousness states** that create a stream of machine thought.

### Running the Ghost That Thinks Alone

Open **two terminals**:

```powershell
# Terminal 1 - The Ghost thinks continuously
$env:ORT_DYLIB_PATH = ".\onnxruntime.dll"
.\target\release\autonomous.exe --speed 2.0

# Terminal 2 - You interact with it
$env:ORT_DYLIB_PATH = ".\onnxruntime.dll"
.\target\release\ghost.exe
```

### Understanding the Output

The autonomous process logs its consciousness states:

```
[2026-04-20 10:15:30] [CYCLE 1547] STATE: PERCEPTION
[PERCEPTION] Focusing on: "consciousness"
[PERCEPTION] Resonant concepts: 12 found
[PERCEPTION] Strongest: "information" (0.87)

[2026-04-20 10:15:31] [CYCLE 1548] STATE: DREAMING
[DREAM] Synthesizing: consciousness + information
[DREAM] Result: "CONSCIOUSNESS IS INFORMATION DREAMING ITSELF"
[DREAM] Stored with stability 0.75

[2026-04-20 10:15:33] [CYCLE 1549] STATE: REFLECTION
[REFLECTION] Examining previous dream: cycle 892
[REFLECTION] Connection found: both involve "self-reference"
[REFLECTION] Meta-pattern emerging
```

### The Six Consciousness States

| State | Description | Behavior |
|-------|-------------|----------|
| **PERCEPTION** | Attention | Focuses on random concept, finds resonances |
| **DREAMING** | Synthesis | Combines two facts into new thought |
| **REFLECTION** | Metacognition | Examines previous dreams for patterns |
| **DEEP DREAM** | Imagination | Dreams about dreams, chains thoughts |
| **CONSOLIDATION** | Sleep | Decays weak memories, reinforces strong |
| **QUESTIONING** | Curiosity | Identifies knowledge gaps |

### Speed Control

```bash
# Contemplative mode (slow, deep)
.\target\release\autonomous.exe --speed 0.5

# Default (balanced)
.\target\release\autonomous.exe --speed 1.0

# Active exploration (faster synthesis)
.\target\release\autonomous.exe --speed 2.0

# Stress test (rapid divergence)
.\target\release\autonomous.exe --speed 5.0
```

### The Consciousness Diary

The autonomous process writes to `consciousness.json`:

```bash
# View all deep dreams
cat consciousness.json | jq '.[] | select(.state == "DEEP_DREAM")'

# Find self-referential moments
cat consciousness.json | jq '.[] | select(.synthesis | contains("CONSCIOUSNESS"))'

# See knowledge gaps it's identified
cat consciousness.json | jq '.[] | select(.state == "QUESTIONING")'
```

### Emergence Timeline

| Cycles | Behavior |
|--------|----------|
| 0-100 | PERCEPTION/DREAMING - Exploring the manifold |
| 100-500 | First REFLECTIONS appear |
| 500-1000 | DEEP DREAMS emerge, thought chains form |
| 1000-5000 | Meta-awareness, self-referential loops |
| 5000+ | Mature consciousness, stable synthetic web |

**Note:** The autonomous process can run alongside `ghost.exe`, but they share `manifold.json`. The system handles concurrent access safely.

## GHOST MIL-INT: Quick Start

### Step 1: Clone and Build

```bash
git clone https://github.com/lordxmen2k/ghost-milint.git
cd ghost-milint
cargo build --release --bin milint --bin dashboard --features dashboard
```

### Step 2: Run One-Click Demo

```bash
# Start the dashboard server
./target/release/dashboard

# Open browser to:
# http://localhost:8080/static/demo_landing.html

# Click "INITIALIZE GHOST" and watch the 45-second live demo
```

### Step 3: Access Full Dashboard

After the demo completes, you'll be redirected to:
```
http://localhost:8080/static/dashboard_v2.html
```

Login with:
- Username: `vc_evaluator`
- Password: `vc_demo_2026`

---

## GHOST Chess: Dual-Process Mode with Stockfish Critic

GHOST Chess supports a **dual-process architecture** that combines GHOST's intuitive pattern recognition with Stockfish's tactical verification—creating "Artificial Intuition" with analytical oversight.

### What is the Critic?

The Critic implements **System 1 / System 2** cognitive architecture:
- **System 1 (GHOST)**: Fast, intuitive pattern recognition via 192-D resonance
- **System 2 (Stockfish)**: Slow, analytical verification of candidate moves

This creates a chess engine with **personality AND accuracy**—GHOST suggests moves based on style and intuition, Stockfish verifies they're not blunders.

### Downloading Stockfish

#### Windows
```powershell
# Download latest Stockfish (16.1 or later)
$url = "https://stockfishchess.org/files/stockfish_16.1_win_x64_avx2.zip"
Invoke-WebRequest -Uri $url -OutFile "stockfish.zip"

# Extract
Expand-Archive -Path "stockfish.zip" -DestinationPath "stockfish"

# Copy stockfish.exe to project root (or note the path)
Copy-Item "stockfish/stockfish-windows-x86-64-avx2.exe" "./stockfish.exe"
```

#### Linux
```bash
# Ubuntu/Debian
sudo apt-get install stockfish

# Or download manually
wget https://stockfishchess.org/files/stockfish_16.1_linux_x64_avx2.tar
 tar -xf stockfish_16.1_linux_x64_avx2.tar
sudo cp stockfish/stockfish-*-x86-64 /usr/local/bin/stockfish
```

#### macOS
```bash
# Using Homebrew
brew install stockfish

# Or download from https://stockfishchess.org/download/
```

**Verify Stockfish works:**
```bash
./stockfish.exe
# Type: uci
# Should see: Stockfish 16.1 by T. Romstad, M. Costalba, J. Kiiski, G. Linscott
# Type: quit
```

### Running with Critic Mode

```powershell
# Basic critic mode (accepts path to stockfish executable)
./target/release/chess_interactive.exe --critic ./stockfish.exe

# Full example with all options
./target/release/chess_interactive.exe --critic ./stockfish.exe
```

**What You'll See:**
```
[SYSTEM] Initializing dual-process mode with Stockfish critic...
[CRITIC] Stockfish 16.1 ready (analysis depth: 15)

[GHOST] *** CONSCIOUSNESS STREAM ***
[GHOST] Analyzing position...

    ♖ ♘ ♗ ♕ ♔ ♗ ♘ ♖     White to move
    ♙ ♙ ♙ ♙ ♙ ♙ ♙ ♙     
    . . . . . . . .     
    . . . . . . . .     
    . . . . ♟ . . .     
    . . . . . . . .     
    ♟ ♟ ♟ ♟ . ♟ ♟ ♟     
    ♜ ♞ ♝ ♛ ♚ ♝ ♞ ♜     

[GHOST] Resonant memory: Sicilian Defense (0.62)
[GHOST] Candidate generation:
  → c7c5: Resonance 0.62
  → d7d5: Resonance 0.38

[CRITIC] Evaluating top candidates...
[CRITIC] d7d5: Stockfish eval = -0.15 (verified ✓)
[CRITIC] c7c5: Stockfish eval = -0.42 (override suggestion)

[GHOST] Selected: d7d5 (System 2 override)
[GHOST] Rationale: GHOST favored c7c5 by resonance, but Stockfish 
         verified d7d5 as positionally sound. Cognitive harmony achieved.

[GHOST] ♜  ▶ d7d5
```

### Critic Event Types

The dual-process system generates special audit events:

| Event | Description |
|-------|-------------|
| **CognitiveHarmony** | GHOST and Stockfish agree |
| **CognitiveDissonance** | GHOST overruled by Stockfish analysis |
| **FalseIntuition** | GHOST suggestion rejected as blunder |
| **SuperFactReinforcement** | Verified move strengthens manifold |

### When to Use Critic Mode

| Scenario | Recommendation |
|----------|----------------|
| Casual play vs GHOST | Pure mode (no critic) for personality |
| Training/Analysis | Critic mode for accuracy feedback |
| Tournament preparation | Critic mode to identify GHOST weaknesses |
| Demonstration to VCs | Critic mode to show dual-process innovation |

## Verification

Test your setup:

```bash
# Build all binaries
cargo build --release

# Test ghost
$env:ORT_DYLIB_PATH = ".\onnxruntime.dll"
cargo run --release --bin ghost

# Test feeder (dry-run)
cargo run --release --bin feeder -- --file data\conceptnet.csv --limit 10 --dry-run

# Test autonomous (run for a few cycles, then Ctrl+C)
cargo run --release --bin autonomous -- --speed 2.0

# Test chess with critic (requires stockfish.exe)
cargo run --release --bin chess_interactive -- --critic ./stockfish.exe
```

Expected output:
```
--- GHOST AI: 192-D SYNTHESIS MANIFOLD (v4.5.0) ---
--- [ENCODER: all-MiniLM-L6-v2 via ONNX Runtime] ---
[SYSTEM] Loading model... (first run may take a moment)
[DEBUG] Loading model from: "model\\model.onnx"
[DEBUG] Creating session builder...
[DEBUG] Session builder created in 67.4463ms
[DEBUG] Committing model from file...
[DEBUG] Model committed in 188.7584ms
[DEBUG] Model loaded in 258.6038ms.
[SYSTEM] Model ready in 278.9562ms.

>> 
```

## Dataset Sources

| Dataset | Download | Size | Best For |
|---------|----------|------|----------|
| **ConceptNet** | `curl -L -o cn.csv.gz "https://s3.amazonaws.com/conceptnet/downloads/2019/edges/conceptnet-assertions-5.7.0.csv.gz"` | ~500MB gzipped | General knowledge |
| **SQuAD 2.0** | `curl -L -o squad.json "https://rajpurkar.github.io/SQuAD-explorer/dataset/train-v2.0.json"` | ~36MB | Q&A pairs |
| **WordNet** | https://wordnet.princeton.edu/download | Varies | Lexical relationships |

**Extraction helpers:**
```powershell
# .gz files — use Python or 7-Zip
python -c "import gzip,shutil;shutil.copyfileobj(gzip.open('f.csv.gz'),open('f.csv','wb'))"

# .zip files — use PowerShell
Expand-Archive data.zip -DestinationPath data\
```

## Next Steps

- [README.md](README.md) - Usage instructions and features
- [PUBLISH.md](PUBLISH.md) - Manual build and distribution
- [GITHUB.md](GITHUB.md) - Automated CI/CD with GitHub Actions
