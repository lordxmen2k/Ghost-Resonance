# Publishing & Distribution Guide

This guide covers building, packaging, and distributing Ghost AI.

## Build Requirements

- **Rust** 1.70+
- **Cargo**
- **ONNX Runtime 1.24+** DLL/library
- Platform-specific toolchain (MSVC on Windows, GCC/Clang on Linux)

## Release Build

### Windows

```powershell
# 1. Ensure correct ONNX Runtime DLL is in project root
# onnxruntime.dll (v1.24.2) should be present

# 2. Build all release binaries
cargo build --release

# 3. Copy required DLLs to output directory
Copy-Item -Path ".\onnxruntime.dll" -Destination ".\target\release\onnxruntime.dll"

# 4. Verify binaries work
.\target\release\ghost.exe
.\target\release\autonomous.exe --help
.\target\release\feeder.exe --help
.\target\release\feeder_conceptnet.exe --help
```

### Linux

```bash
# 1. Build release binaries
cargo build --release

# 2. Ensure ONNX Runtime is in library path
# (Should be in /usr/local/lib or use LD_LIBRARY_PATH)

# 3. Verify
LD_LIBRARY_PATH=/usr/local/lib ./target/release/ghost
LD_LIBRARY_PATH=/usr/local/lib ./target/release/autonomous --help
LD_LIBRARY_PATH=/usr/local/lib ./target/release/feeder --help
LD_LIBRARY_PATH=/usr/local/lib ./target/release/feeder_conceptnet --help
```

### macOS

```bash
# 1. Build release binaries
cargo build --release

# 2. Ensure ONNX Runtime is in library path
for bin in ghost autonomous feeder feeder_conceptnet; do
  install_name_tool -change \
    @rpath/libonnxruntime.1.24.2.dylib \
    /usr/local/lib/libonnxruntime.1.24.2.dylib \
    ./target/release/$bin
done

# 3. Verify
./target/release/ghost
./target/release/autonomous --help
./target/release/feeder --help
./target/release/feeder_conceptnet --help
```

## Packaging for Distribution

### Windows Package Structure

```
ghost-ai-v4.5.0-windows/
├── ghost.exe                # Main GHOST interface
├── autonomous.exe           # Autonomous consciousness process
├── feeder.exe               # Generic dataset import tool
├── feeder_conceptnet.exe    # ConceptNet-specific bulk importer
├── onnxruntime.dll          # Required: ONNX Runtime library
├── model/                   # Model files (auto-download on first run)
│   ├── model.onnx           # 90MB - embedding model
│   └── tokenizer.json       # 460KB - tokenizer config
├── manifold.json            # User data (auto-created)
├── consciousness.json       # Ghost's diary (auto-created by autonomous)
└── data/                    # Optional: Datasets for import
    └── conceptnet.csv       # Example: ConceptNet assertions
```

### Create Windows ZIP

```powershell
$version = "4.5.0"
$folder = "ghost-ai-v$version-windows"

# Create distribution folder
New-Item -ItemType Directory -Force -Path $folder

# Copy executables and DLL
Copy-Item "target\release\ghost.exe" $folder
Copy-Item "target\release\autonomous.exe" $folder
Copy-Item "target\release\feeder.exe" $folder
Copy-Item "target\release\feeder_conceptnet.exe" $folder
Copy-Item "onnxruntime.dll" $folder

# Create model folder (empty - will download on first run)
New-Item -ItemType Directory -Force -Path "$folder\model"

# Create README
@"
Ghost AI v$version

Main interface:     ghost.exe
Autonomous mind:    autonomous.exe --speed 2.0
Generic import:     feeder.exe --file data\dataset.csv --limit 10000
ConceptNet import:  feeder_conceptnet.exe --file data\assertions.csv --limit 50000

Model files will download automatically on first run (~90MB).
Or pre-download to model/ folder.

See README.md for usage instructions.
"@ | Out-File -FilePath "$folder\README.txt"

# Create ZIP
Compress-Archive -Path $folder -DestinationPath "$folder.zip" -Force

Write-Host "Created: $folder.zip"
```

### Linux Package Structure

```
ghost-ai-v4.5.0-linux/
├── ghost_resonance        # Main executable
├── model/                 # Model files
│   ├── model.onnx
│   └── tokenizer.json
└── manifold.json          # User data
```

**Note**: On Linux, ONNX Runtime is typically installed system-wide.

### Create Linux tarball

```bash
VERSION="4.5.0"
FOLDER="ghost-ai-v${VERSION}-linux"

# Create distribution folder
mkdir -p "$FOLDER/model"

# Copy executables
cp target/release/ghost "$FOLDER/"
cp target/release/autonomous "$FOLDER/"
cp target/release/feeder "$FOLDER/"
cp target/release/feeder_conceptnet "$FOLDER/"

# Create install script
cat > "$FOLDER/install.sh" << 'EOF'
#!/bin/bash
# Check for ONNX Runtime
if ! ldconfig -p | grep -q onnxruntime; then
    echo "ONNX Runtime not found. Install with:"
    echo "  sudo apt-get install libonnxruntime-dev"
    echo "Or download from: https://github.com/microsoft/onnxruntime/releases"
    exit 1
fi
echo "Ghost AI ready to run:"
echo "  ./ghost                    - Main interface"
echo "  ./autonomous --speed 2.0   - Autonomous consciousness"
echo "  ./feeder --help            - Generic dataset import"
echo "  ./feeder_conceptnet --help - ConceptNet bulk importer"
EOF
chmod +x "$FOLDER/install.sh"

# Create tarball
tar -czf "${FOLDER}.tar.gz" "$FOLDER"
echo "Created: ${FOLDER}.tar.gz"
```

## Cross-Compilation

### Windows → Linux

```bash
# Install cross-compilation toolchain
rustup target add x86_64-unknown-linux-gnu

# On Linux system or WSL:
cargo build --release --target x86_64-unknown-linux-gnu
```

### Linux → Windows

```bash
# Install mingw toolchain
rustup target add x86_64-pc-windows-gnu

# Build (requires mingw-w64)
cargo build --release --target x86_64-pc-windows-gnu
```

## Docker Build

```dockerfile
# Dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN apt-get update && apt-get install -y libonnxruntime-dev
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libonnxruntime1.24
COPY --from=builder /app/target/release/ghost_resonance /usr/local/bin/
COPY --from=builder /app/model /app/model
WORKDIR /app
CMD ["ghost_resonance"]
```

## Pre-downloaded Model Package

For offline/air-gapped environments, include the model files:

### Download Models Script

```powershell
# download-models.ps1
$urls = @{
    "model/model.onnx" = "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/onnx/model.onnx"
    "model/tokenizer.json" = "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/tokenizer.json"
}

New-Item -ItemType Directory -Force -Path "model"

foreach ($file in $urls.Keys) {
    if (Test-Path $file) {
        Write-Host "$file already exists, skipping"
    } else {
        Write-Host "Downloading $file..."
        Invoke-WebRequest -Uri $urls[$file] -OutFile $file
    }
}
```

## Version Compatibility Matrix

| Component | Version | Compatibility |
|-----------|---------|---------------|
| Ghost AI | 4.5.0 | Current |
| ort crate | 2.0.0-rc.12 | ONNX Runtime 1.24+ |
| ONNX Runtime | 1.24.2 | ✅ Recommended |
| ONNX Runtime | 1.19.2 | ❌ Incompatible |
| Model | all-MiniLM-L6-v2 | Any ONNX variant |

## GitHub Actions CI/CD

```yaml
# .github/workflows/release.yml
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  build-windows:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-action@stable
      
      - name: Download ONNX Runtime
        run: |
          $url = "https://github.com/microsoft/onnxruntime/releases/download/v1.24.2/onnxruntime-win-x64-1.24.2.zip"
          Invoke-WebRequest -Uri $url -OutFile "ort.zip"
          Expand-Archive -Path "ort.zip" -DestinationPath "ort"
          Copy-Item "ort/onnxruntime-win-x64-1.24.2/lib/onnxruntime.dll" "."
      
      - name: Build
        run: cargo build --release
      
      - name: Package
        run: |
          mkdir dist
          Copy-Item "target/release/ghost.exe" dist/
          Copy-Item "target/release/feeder.exe" dist/
          Copy-Item "target/release/feeder_conceptnet.exe" dist/
          Copy-Item "onnxruntime.dll" dist/
          Copy-Item "README.md" dist/
          Compress-Archive -Path dist/* -DestinationPath ghost-ai-windows.zip
      
      - name: Upload
        uses: actions/upload-artifact@v4
        with:
          name: ghost-ai-windows
          path: ghost-ai-windows.zip
```

## Update Procedures

### Updating ONNX Runtime

1. Check `ort` crate requirements in `Cargo.toml`
2. Download matching ONNX Runtime version
3. Replace `onnxruntime.dll` (or system library)
4. Test: `cargo run --release`
5. Update version references in documentation

### Adding New Dataset Adapters

The feeder supports pluggable dataset adapters. To add a new dataset:

1. **Create parser function** in `src/feeder.rs`:
```rust
fn parse_mydata(path: &Path) -> Result<Vec<Record>, Box<dyn Error>> {
    // Parse your format
    // Return Vec<Record> where Record { question, answer }
}
```

2. **Register in dataset match**:
```rust
match dataset {
    "conceptnet" => parse_conceptnet(path)?,
    "squad" => parse_squad(path)?,
    "mydata" => parse_mydata(path)?,  // Add your parser
    _ => auto_detect(path)?,
}
```

3. **Test**:
```bash
cargo run --release --bin feeder -- --dataset mydata --file data/myfile.ext --limit 100 --dry-run
```

### Updating the Model

1. Replace files in `model/` directory
2. Test embeddings: `cargo test`
3. Update model references in README

## Distribution Checklist

### Manual Distribution
- [ ] All binaries built in release mode (ghost, autonomous, feeder, feeder_conceptnet)
- [ ] Correct ONNX Runtime DLL/library included/linked
- [ ] Version number updated in `Cargo.toml`
- [ ] Documentation updated (README, SETUP, PUBLISH)
- [ ] Autonomous tested (run for 100+ cycles)
- [ ] Feeder tested with sample dataset
- [ ] ConceptNet feeder tested with dry-run
- [ ] Tested on clean system
- [ ] License file included
- [ ] Changelog updated
- [ ] Dataset sources documented

### GitHub Actions Distribution (Recommended)
See [GITHUB.md](GITHUB.md) for automated CI/CD workflow.

- [ ] Repository secrets configured (if needed)
- [ ] GitHub Actions workflows in `.github/workflows/`
- [ ] Version bumped and committed
- [ ] Tag created: `git tag -a vX.Y.Z -m "Release vX.Y.Z"`
- [ ] Tag pushed: `git push origin vX.Y.Z`
- [ ] GitHub Actions completes successfully
- [ ] All 3 platform assets uploaded to release
- [ ] Release notes generated
- [ ] Release published

## GitHub Actions CI/CD

For automated building and releasing via GitHub Actions, see [GITHUB.md](GITHUB.md) which includes:
- Complete CI/CD workflow configurations
- Automated release creation
- Multi-platform builds
- Version management
- Troubleshooting guide

## Support

For issues with distribution, see [SETUP.md](SETUP.md) or file an issue.
