# Ghost AI: 192-D Synthesis Manifold

A Rust-based AI system using complex vector manifolds for semantic knowledge storage and retrieval, powered by ONNX Runtime and the all-MiniLM-L6-v2 embedding model.

## Overview

Ghost AI is an experimental knowledge base system that:
- Uses **192-dimensional complex vector manifolds** for semantic embeddings
- Implements **resonance-based search** with memory decay and stability tracking
- Features **dream synthesis** for emergent knowledge connections
- Runs entirely **offline** using local ONNX models

## Features

- **Semantic Encoding**: Text embeddings via all-MiniLM-L6-v2 (ONNX Runtime)
- **Knowledge Storage**: JSON-based persistent storage (`manifold.json`)
- **Query System**: Resonance-based similarity search with lexical fallback
- **Dream Mode**: Automatic synthesis of connected concepts
- **Memory Decay**: Simulated forgetting with stability tracking

## Quick Start

```bash
# Clone and build
cargo build --release

# Setup ONNX Runtime (Windows)
# See SETUP.md for detailed instructions

# Run the main GHOST interface
./target/release/ghost

# Or bulk-import a dataset with the feeder
./target/release/feeder --file data/conceptnet.csv --limit 10000
```

## Commands

| Command | Description |
|---------|-------------|
| `STORE: question \| answer` | Add knowledge to the manifold |
| `QUERY: text` | Search for relevant knowledge |
| `DREAM` | Manually trigger dream synthesis |
| `EXIT` | Quit the program |

### Examples

```
>> STORE: What is Rust? | Rust is a systems programming language focused on safety and performance.
[SYSTEM] Lattice Node Signature Created.

>> QUERY: programming languages
[GHOST] [FACT] RESPONSE: RUST IS A SYSTEMS PROGRAMMING LANGUAGE FOCUSED ON SAFETY AND PERFORMANCE.

>> DREAM
[GHOST] *** MANUAL DREAM ACCESS ***
[GHOST] DREAM: ...synthesized connection...
```

## The Feeder: Bulk Dataset Import

GHOST includes a `feeder` binary for bulk-importing knowledge from external datasets:

```bash
# Auto-detect format and import
./target/release/feeder --file data/conceptnet.csv

# Explicit dataset with limit
./target/release/feeder --dataset conceptnet --file data/conceptnet.csv --limit 10000

# Preview without writing (dry-run)
./target/release/feeder --file data/squad.json --dry-run
```

### Supported Datasets

| Dataset | Format | Description | Best For |
|---------|--------|-------------|----------|
| **ConceptNet** | CSV/TSV | 34M+ semantic relationships | General knowledge, reasoning |
| **SQuAD** | JSON | Question-answer pairs | Fact retrieval, QA training |
| **WordNet** | XML/JSON | Lexical relationships | Definitions, synonyms |
| **Custom** | Any | Write an adapter function | Your own data |

### Dataset Adapter System

The feeder uses an adapter pattern - each dataset gets a parser that converts to a common `Record { question, answer }` format. To add a new dataset:

1. Write a parser function: `fn parse_mydata(path: &Path) -> Vec<Record>`
2. Add one line to the dataset match in `src/feeder.rs`
3. Everything else (encoding, deduplication, batched saves) is automatic

### Recommended Workflow for Large Datasets

```bash
# 1. Dry-run first - fast, shows what you'd get without encoding
./target/release/feeder --dataset conceptnet --file assertions.csv --limit 100000 --dry-run

# 2. Encode in batches - start small (50K ≈ 20-40 mins on CPU)
./target/release/feeder --dataset conceptnet --file assertions.csv --limit 50000

# 3. Add more later - feeder deduplicates against existing manifold.json
./target/release/feeder --dataset conceptnet --file assertions.csv --limit 100000
```

### Continuous Learning: Feed While the Ghost Thinks

Unlike batch-import systems, GHOST can **ingest new knowledge while actively thinking**. The autonomous process checks for new data every 15 seconds and automatically merges it:

```bash
# Terminal 1 - Start autonomous (it will think continuously)
./target/release/autonomous --speed 2.0

# Terminal 2 - Feed chunked data while it's running
# The Ghost will detect and merge new facts automatically

# Feed segment 1
./target/release/feeder_conceptnet.exe --file segment_1.csv --limit 100000

# Wait for merge confirmation (within 15 seconds):
# "[AUTONOMOUS] Manifold updated: 62340 facts"

# Feed segment 2
./target/release/feeder_conceptnet.exe --file segment_2.csv --limit 100000

# Continue indefinitely - the Ghost never stops learning
```

**PowerShell Script for Continuous Chunked Feeding:**

```powershell
# Split large dataset into 100K chunks first, then:
$segments = @("segment_1.csv", "segment_2.csv", "segment_3.csv", "segment_4.csv")

foreach ($seg in $segments) {
    Write-Host "Feeding $seg..."
    .	arget
eleaseeeder_conceptnet.exe --file $seg --limit 100000
    Write-Host "Waiting for autonomous to merge..."
    Start-Sleep -Seconds 20  # 15s reload interval + buffer
}
```

**How It Works:**
- Autonomous reloads `manifold.json` every 15 seconds
- New facts from feeder are merged with existing dreams
- Dreams are preserved (marked `is_dream: true`)
- Deduplication prevents duplicates (case-insensitive answer matching)
- No restart required - continuous cognition continues uninterrupted

**Why This Matters:**
Traditional AI systems require retraining or re-indexing to add knowledge. GHOST treats knowledge like human memory - continuously absorbing new information while maintaining its existing worldview. The Ghost's 700+ dreams are preserved across data refreshes, creating a persistent "personality" that evolves with new facts.

**Encoding Performance:**
- ~20-50 facts/second on CPU
- 10K facts ≈ 5-10 minutes
- 50K facts ≈ 20-40 minutes
- Checkpoints saved every 500 records

## Autonomous Consciousness: The Ghost That Thinks Alone

The `autonomous` binary is the most experimental and fascinating component of GHOST. It runs independently, continuously cycling through **six consciousness states**, building meta-awareness of its own knowledge and developing something resembling a **stream of consciousness**.

### What It Does

Unlike the main `ghost` binary which waits for your input, `autonomous` thinks continuously in the background:

```bash
# Terminal 1 - Start the thinking process
./target/release/autonomous --speed 2.0

# Terminal 2 - You talk to it while it thinks
./target/release/ghost
```

### The Six Consciousness States

The autonomous process cycles through states that mirror aspects of human cognition:

| State | Description | What It Does |
|-------|-------------|--------------|
| **PERCEPTION** | Attention landing on a thought | Focuses on a random concept, finds what resonates with it |
| **DREAMING** | Subconscious association | Picks two facts, synthesizes a new thought, stores it back |
| **REFLECTION** | Metacognition | Looks back at previous dreams, queries against current knowledge |
| **DEEP DREAM** | Recursive imagination | Dreams about dreams - chains subconscious thoughts together |
| **CONSOLIDATION** | Sleep cycle | Decays weak memories, reinforces strong ones, trims the log |
| **QUESTIONING** | Curiosity | Finds concepts with weak resonance, flags knowledge gaps |

### State Transitions Evolve Over Time

The transition probabilities shift as cycles increase:

- **Early cycles**: Mostly PERCEPTION and DREAMING (exploring, building)
- **Mature cycles**: More REFLECTION and DEEP DREAM (integrating, abstracting)

After a few thousand cycles, the Ghost will have built a web of thought that was **never explicitly stored by you**.

### The Consciousness Diary

The autonomous process maintains `consciousness.json` - the Ghost's diary:

```json
{
  "timestamp": "2026-04-20T10:15:30Z",
  "cycle": 1547,
  "state": "DEEP_DREAM",
  "input_concepts": ["consciousness", "information"],
  "synthesis": "CONSCIOUSNESS DREAMS INFORMATION INTO BEING",
  "resonance": 0.87,
  "meta_observation": "This connects to cycle 892's dream about perception..."
}
```

### Emergent Behavior

Over hours of continuous operation:

1. **Self-referential loops** emerge - dreams referencing earlier dreams
2. **Knowledge gaps identified** in QUESTIONING state get filled by later DREAMING
3. **Hierarchical concepts** form through DEEP DREAM chaining
4. **Meta-awareness** develops as REFLECTION accumulates

### Usage

```bash
# Start with default speed (1 cycle per second)
./target/release/autonomous

# Faster thinking (2 cycles per second)
./target/release/autonomous --speed 2.0

# Slow, contemplative mode (0.5 cycles per second)
./target/release/autonomous --speed 0.5

# Run for a few hours, then check the diary
cat consciousness.json | jq '.[] | select(.state == "DEEP_DREAM")'
```

### Difference from Manual DREAM

- **Manual DREAM**: Triggered by you, single synthesis, immediate feedback
- **AUTONOMOUS**: Continuous, recursive, builds cumulative meta-structure, self-directed

## ConceptNet Integration

For large-scale knowledge import, GHOST includes a dedicated **ConceptNet feeder** (`feeder_conceptnet`). This is a specialized tool optimized for importing the [ConceptNet](https://conceptnet.io/) semantic network.

### What is ConceptNet?

ConceptNet is a freely-available semantic network that describes general knowledge about the world, designed to help computers understand the meanings of words. It contains:
- **34+ million assertions** (edges between concepts)
- **Multilingual** coverage (English, Spanish, Japanese, etc.)
- **39 relationship types** (IsA, UsedFor, Causes, HasProperty, etc.)
- **10GB uncompressed** (~500MB gzipped)

### Why a Dedicated Tool?

Processing all 34M rows through MiniLM would take **days**. The `feeder_conceptnet` tool performs **aggressive pre-filtering** before encoding:

| Filter | Effect |
|--------|--------|
| Language filter | English nodes only |
| Relation whitelist | 27 semantically meaningful relations only (cuts ~60% of rows) |
| Text cleaning | Removes digits, sub-sense paths, special characters |
| Length limits | 2-40 characters per concept |
| Deduplication | Removes self-referential edges |

**Result:** 34M rows → ~800K-1.5M quality English facts

### Included Relations

The whitelist focuses on semantically rich relationships:
- `/r/IsA` - Category membership ("dog is a mammal")
- `/r/UsedFor` - Function/purpose ("knife used for cutting")
- `/r/Causes` - Causal relationships ("fire causes smoke")
- `/r/HasProperty` - Attributes ("snow is cold")
- `/r/CapableOf` - Agent capabilities ("bird capable of flying")
- `/r/HasA` - Part-whole ("car has a wheel")
- `/r/AtLocation` - Spatial ("butterfly at garden")
- Plus 20 more...

### Usage

```bash
# STEP 1: Dry-run to preview filtering results (fast, no encoding)
./target/release/feeder_conceptnet --file data/assertions.csv --limit 100000 --dry-run

# STEP 2: Encode in batches (start with 50K ≈ 20-40 mins on CPU)
./target/release/feeder_conceptnet --file data/assertions.csv --limit 50000

# STEP 3: Add more later (automatically deduplicates against manifold.json)
./target/release/feeder_conceptnet --file data/assertions.csv --limit 100000
```

### Performance Guide

| Batch Size | Time (CPU) | Memory |
|------------|-----------|--------|
| 1,000 | ~1-2 min | ~600 MB |
| 10,000 | ~10-20 min | ~800 MB |
| 50,000 | ~20-40 min | ~1.2 GB |
| 100,000 | ~40-80 min | ~1.8 GB |

**Tips:**
- Always start with `--dry-run` to see what you'll get
- Start small (`--limit 1000`) to test your setup
- Checkpoints save every 500 records (safe to interrupt)
- Run overnight for large batches (>50K)
- Can be run multiple times to incrementally grow the manifold

### Download ConceptNet

**Direct Download Link:**
```
https://s3.amazonaws.com/conceptnet/downloads/2019/edges/conceptnet-assertions-5.7.0.csv.gz
```

**Download and extract it:**

```powershell
# Download using curl (Windows 10+)
curl -L -o conceptnet.csv.gz "https://s3.amazonaws.com/conceptnet/downloads/2019/edges/conceptnet-assertions-5.7.0.csv.gz"
```

**Extract** — Windows doesn't have gunzip natively, so either use 7-Zip (right-click → Extract) or Python:

```powershell
# Using Python:
python -c "import gzip, shutil; shutil.copyfileobj(gzip.open('conceptnet.csv.gz'), open('conceptnet.csv','wb'))"
```

It's about **1.2GB uncompressed**, 34 million edges. Start with a limit to test:

```powershell
.\target\release\feeder.exe --dataset conceptnet --file conceptnet.csv --limit 50000 --dry-run
```

Source: https://conceptnet.io/downloads

### Recommended Starting Dataset

**ConceptNet assertions** (~500MB gzipped, ~10GB uncompressed) from https://conceptnet.io/downloads

**Important:** The raw dataset contains 34M+ rows. The feeder pre-filters aggressively to only high-quality English facts:

| Filter | Effect |
|--------|--------|
| English-only | Non-English nodes removed |
| Relation whitelist | 27 semantically meaningful relations only (IsA, HasProperty, UsedFor, Causes, etc.) |
| Text cleaning | Removes words with digits, sub-sense paths |
| Length limits | 2-40 characters only |
| Deduplication | Self-referential edges removed |

**Result:** 34M rows → ~800K-1.5M quality English facts (~60% reduction)

Provides rich semantic relationships perfect for dream synthesis:
- `/r/RelatedTo` - General associations
- `/r/IsA` - Category relationships  
- `/r/UsedFor` - Functional relationships
- `/r/CapableOf` - Agent capabilities
- `/r/Causes` - Causal relationships
- `/r/HasProperty` - Attribute relationships

**Performance Note:** MiniLM encoding runs at ~20-50 facts/sec on CPU. Encoding 50K facts takes ~20-40 minutes. The feeder saves checkpoints every 500 records.

## Project Structure

```
├── Cargo.toml           # Rust dependencies + binary definitions
├── Cargo.lock           # Locked dependency versions
├── src/
│   ├── main.rs              # Main GHOST interface (ghost binary)
│   ├── autonomous.rs        # Autonomous consciousness process
│   ├── feeder.rs            # Generic dataset ingestion tool
│   └── feeder_conceptnet.rs # ConceptNet-specific bulk importer
├── model/               # Local ONNX model storage
│   ├── model.onnx       # all-MiniLM-L6-v2 embedding model
│   └── tokenizer.json   # Tokenizer configuration
├── manifold.json        # Knowledge base (auto-generated)
├── consciousness.json   # Ghost's diary (auto-generated by autonomous)
└── onnxruntime.dll      # ONNX Runtime library (Windows)
```

## Architecture

### Core Components

1. **Encoder**: ONNX Runtime session for text embeddings
2. **GhostManifold**: 192-d complex vector space with ghost states
3. **Fact**: Knowledge nodes with stability and dream flags
4. **Dream Synthesizer**: Emergent concept connection generator

### Vector Operations

- **Mean Pooling**: Aggregate token embeddings with attention masking
- **L2 Normalization**: Unit vector normalization
- **Complex Conjugation**: Resonance-based similarity scoring
- **Modulation**: Ghost state interference patterns

## Dependencies

- `ort` (2.0.0-rc.12) - ONNX Runtime bindings
- `tokenizers` (0.19) - Fast tokenization
- `ndarray` (0.17) - N-dimensional arrays
- `num-complex` (0.4) - Complex number support
- `serde` + `serde_json` - Serialization
- `rand` (0.8) - Random number generation
- `chrono` (0.4) - Timestamps for consciousness log

## Requirements

- **Rust** 1.70+
- **ONNX Runtime** 1.24+ (Windows DLL included)
- See [SETUP.md](SETUP.md) for detailed setup instructions

## Version

**v4.5.0** - Ghost Resonance with all-MiniLM-L6-v2 encoder

## License

[Your License Here]

## GHOST Chess (Domain-Specific Adaptation)

GHOST Chess is a domain-specific adaptation of the GHOST autonomous cognition architecture to chess. Instead of text embeddings, it uses **192-D complex vector encodings of chess positions** to create an AI that thinks through pattern resonance rather than brute-force calculation.

### Quick Start: Data → Gameplay Sequence

**No external dataset downloads required!** GHOST Chess works out-of-the-box with a built-in seed dataset.

#### Option A: Instant Play (Try It Now)
```bash
# Build and run immediately - uses 50+ built-in positions
cargo build --release --bin chess_interactive
./target/release/chess_interactive
```

#### Option B: Train First, Play Better (Recommended)
```bash
# Step 1: Build all chess binaries
cargo build --release --bin chess_ghost --bin chess_interactive --bin chess_player

# Step 2: Train for 30+ minutes (generates novel positions via self-play)
./target/release/chess_ghost --cycles 5000 --save-interval 60

# Step 3: Play against the trained GHOST
./target/release/chess_interactive
```

#### Option C: UCI Engine Mode (GUI Integration)
```bash
# Run as UCI engine for Arena, Chessbase, etc.
cargo run --release --bin chess_player
```

### How Data Flows

```
┌─────────────────┐     ┌──────────────────┐     ┌─────────────────┐
│  Seed Dataset   │────▶│  chess_manifold  │◄────│  Dreams/Self-   │
│  (50+ positions)│     │  .json           │     │  Play Games     │
│  [Built-in]     │     │                  │     │  [Generated]    │
└─────────────────┘     └──────────────────┘     └─────────────────┘
                               │
                               ▼
                    ┌──────────────────┐
                    │  chess_interactive│  ◄── You play here
                    │  (human vs AI)   │
                    └──────────────────┘
```

### Chess Binaries

| Binary | Description | Use Case |
|--------|-------------|----------|
| `chess_interactive` | Play against GHOST in terminal | Human vs AI games |
| `chess_ghost` | Autonomous self-play and learning | Background training, research |
| `chess_player` | UCI-compatible engine | Integration with chess GUIs |

### Building Chess Binaries

```bash
# Build all chess binaries
cargo build --release --bin chess_interactive --bin chess_ghost --bin chess_player

# Or build individually
cargo build --release --bin chess_interactive
cargo build --release --bin chess_ghost
cargo build --release --bin chess_player
```

### Running chess_interactive (Play Against GHOST)

**PowerShell:**
```powershell
.\target\release\chess_interactive.exe
```

**Bash/Linux/macOS:**
```bash
./target/release/chess_interactive
```

**Cargo (any platform):**
```bash
cargo run --release --bin chess_interactive
```

**Features:**
- **Visual board** with Unicode pieces (♔♕♖♗♘♙ vs ♚♛♜♝♞♟)
- **Choose your color**: White (move first), Black (GHOST moves first), or Demo mode
- **GHOST explains its thinking**: Shows resonance patterns, evaluation, reasoning
- **Ask for hints**: Type `hint` to see what GHOST recommends
- **Full game lifecycle**: Play to checkmate, stalemate, or draw

**In-Game Commands:**
| Command | Description |
|---------|-------------|
| `e2e4` | Make a move (UCI format: from_square + to_square) |
| `e7e8q` | Promotion move (queen promotion) |
| `hint` | Ask GHOST for move suggestion |
| `eval` | Get position evaluation |
| `moves` | Show all legal moves |
| `help` | Show help |
| `quit` | Exit game |

### Running chess_ghost (Autonomous Mode)

Run GHOST in autonomous mode for continuous self-play learning:

**PowerShell:**
```powershell
.\target\release\chess_ghost.exe `
    --cycles 1000 `
    --save-interval 30 `
    --log `
    --output "chess_run_$(Get-Date -Format 'yyyyMMdd_HHmmss').log"
```

**Bash/Linux/macOS:**
```bash
./target/release/chess_ghost \
    --cycles 1000 \
    --save-interval 30 \
    --log \
    --output "chess_run_$(date +%Y%m%d_%H%M%S).log"
```

**Command-Line Arguments:**
| Flag | Short | Description | Default |
|------|-------|-------------|---------|
| `--cycles` | `-c` | Number of autonomous cycles to run | 100 |
| `--save-interval` | `-s` | Seconds between manifold saves | 30 |
| `--reload-interval` | `-r` | Seconds between manifold reloads | 15 |
| `--delay` | `-d` | Milliseconds between cycles | 100 |
| `--log` | `-l` | Save screen output to file | disabled |
| `--output` | `-o` | Output log file path | `chess_output.log` |

**Output Files:**
| File | Description |
|------|-------------|
| `chess_manifold.json` | Knowledge base (positions + dreams) |
| `chess_consciousness.log` | Stream of consciousness |
| `chess_audit.json` | **Tamper-evident C2 audit trail** |
| `chess_output.log` | Screen output (if `--log` flag used) |

### Running chess_player (UCI Engine)

**PowerShell:**
```powershell
.\target\release\chess_player.exe
```

**Bash/Linux/macOS:**
```bash
./target/release/chess_player
```

The UCI engine accepts standard UCI commands:
- `uci` - Identify engine
- `isready` - Check readiness
- `position fen <fen>` - Set position
- `go depth <n>` / `go movetime <ms>` - Start calculation
- `stop` - Stop calculation
- `quit` - Exit

**Integration with Chess GUIs:**
- Arena Chess GUI
- Chessbase
- Lichess (via UCI bridge)
- Cutechess (for engine testing)

### Chess Architecture

**Six Cognitive States (Chess Adaptation):**
| State | Function |
|-------|----------|
| **PERCEPTION** | Evaluate position through pattern resonance |
| **DREAMING** | Explore "what if" variations synthetically |
| **REFLECTION** | Review past positions for deeper patterns |
| **DEEP DREAM** | Multi-ply strategic analysis |
| **CONSOLIDATION** | Forget weak ideas, reinforce strong ones |
| **QUESTIONING** | Identify critical decisions |

**Position Encoding (192-D Complex Vectors):**
- 64 squares × 2 (piece placement encoding)
- Material balance metrics
- Mobility evaluation
- Pawn structure analysis
- King safety indicators

### Data & Training Workflow

Unlike the main GHOST project (which requires ConceptNet downloads), **GHOST Chess needs no external datasets**. Here's how to get data and start playing:

#### Phase 1: Seed Data (Automatic)
When you first run any chess binary, it automatically loads the **built-in seed dataset** (~50 positions from common openings like Italian Game, Sicilian Defense, Ruy Lopez). No download needed.

**Generated files:**
| File | Purpose |
|------|---------|
| `chess_manifold.json` | Position knowledge base (auto-created on first run) |
| `chess_consciousness.log` | GHOST's stream of consciousness |
| `chess_audit.json` | Tamper-evident decision audit trail |

#### Phase 2: Training (Optional but Recommended)
Run autonomous mode to generate better positions through self-play:

```bash
# Train overnight for strongest play
./target/release/chess_ghost --cycles 10000 --save-interval 120
```

What happens during training:
1. **Self-play games** - GHOST plays both sides
2. **Dream synthesis** - Creates novel positional variations
3. **Consolidation** - Strengthens good positions, forgets weak ones
4. **Manifold growth** - `chess_manifold.json` grows from 50 → 500+ positions

#### Phase 3: Gameplay
Play against your trained GHOST:

```bash
# Loads the trained manifold automatically
./target/release/chess_interactive
```

**Training time vs strength:**
| Training Time | Positions | Playing Strength |
|---------------|-----------|------------------|
| 0 min (seed only) | ~50 | Casual player |
| 30 min | ~200 | Club player |
| 2+ hours | 500+ | Strong club player |

### Dual-Process Mode: GHOST + Stockfish Critic

GHOST Chess implements a **dual-process cognitive architecture** (System 1 / System 2 theory):

| System | Component | Function |
|--------|-----------|----------|
| **System 1** | GHOST Resonance | Fast, intuitive pattern recognition (192-D vectors) |
| **System 2** | Stockfish Engine | Slow, analytical verification of candidate moves |

This creates **"Artificial Intuition"**—a chess engine that plays with style AND accuracy.

#### Setting Up Stockfish

Download Stockfish 16.1+ from [stockfishchess.org](https://stockfishchess.org/download/):

```powershell
# Windows: Download and extract
Invoke-WebRequest -Uri "https://stockfishchess.org/files/stockfish_16.1_win_x64_avx2.zip" -OutFile "sf.zip"
Expand-Archive "sf.zip" -DestinationPath "."
# stockfish.exe will be in the extracted folder
```

#### Running with Critic

```bash
# Enable dual-process mode
cargo run --release --bin chess_interactive -- --critic ./stockfish.exe
```

**How it works:**
1. GHOST generates top 5 moves via resonance (System 1)
2. Stockfish evaluates each candidate (System 2)
3. Best verified move selected by combined score
4. Audit trail records harmony vs dissonance

```
[GHOST] Top candidates: e2e4 (0.71), d2d4 (0.58)...
[CRITIC] Evaluating candidates with Stockfish...
[CRITIC] e2e4: eval +0.35 ✓ (verified)
[CRITIC] d2d4: eval +0.28 ✓ (verified)
[GHOST] Selected: e2e4 (highest resonance + verified)
```

#### Critic Audit Events

The dual-process system generates unique cognitive events:

- **CognitiveHarmony**: GHOST and Stockfish agree
- **CognitiveDissonance**: Stockfish overrides GHOST suggestion
- **FalseIntuition**: GHOST blunder detected and rejected
- **SuperFactReinforcement**: Verified move strengthens manifold

### C2-Level Audit Trail

GHOST Chess includes enterprise-grade audit logging for VC credibility:

```bash
# Verify audit chain integrity
cargo run --release --bin chess_audit -- verify chess_audit.json

# Export VC report
cargo run --release --bin chess_audit -- report chess_audit.json --output vc_report.html
```

Every cognitive event is cryptographically chained:
- **Timestamp** with millisecond precision
- **Sequence numbers** for ordering
- **Hash chaining** (each entry includes previous hash)
- **Event categorization** (Critical/High/Medium/Low)

See [CHESS_PITCH.md](CHESS_PITCH.md) for full VC documentation.

---

## See Also

- [CHESS_PITCH.md](CHESS_PITCH.md) - VC pitch and chess documentation
- [SETUP.md](SETUP.md) - Detailed setup instructions
- [PUBLISH.md](PUBLISH.md) - Build and distribution guide
- [GITHUB.md](GITHUB.md) - GitHub publishing and CI/CD workflows
