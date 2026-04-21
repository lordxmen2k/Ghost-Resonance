# GitHub Publishing Guide

This guide covers setting up GitHub repository, automated CI/CD with GitHub Actions, and release management for GHOST.

## Table of Contents

1. [Repository Setup](#repository-setup)
2. [GitHub Actions Workflow](#github-actions-workflow)
3. [Release Process](#release-process)
4. [Version Management](#version-management)
5. [Troubleshooting](#troubleshooting)

---

## Repository Setup

### Initial Repository Structure

```
ghost-ai/
├── .github/
│   └── workflows/
│       ├── ci.yml          # Continuous integration
│       └── release.yml     # Release automation
├── src/
│   ├── main.rs             # Main GHOST interface
│   ├── autonomous.rs       # Autonomous consciousness
│   ├── feeder.rs           # Generic dataset feeder
│   └── feeder_conceptnet.rs # ConceptNet feeder
├── model/                  # ML models (download at runtime, Git LFS optional)
│   ├── .gitkeep
│   └── README.md
├── data/                   # Datasets (not tracked in git)
│   ├── .gitkeep
│   └── README.md
├── releases/               # Distribution packages (built by CI)
│   └── .gitkeep
├── logs/                   # Runtime logs (not tracked)
│   └── .gitkeep
├── Cargo.toml
├── Cargo.lock
├── README.md
├── SETUP.md
├── PUBLISH.md
├── GITHUB.md              # This file
├── RESEARCH.html
├── LICENSE
└── .gitignore
```

### Folder Purposes

| Folder | Tracked | Purpose |
|--------|---------|---------|
| `src/` | **Yes** (selective) | Only 4 binary source files tracked |
| `model/` | Partial | Small configs tracked; large `.onnx` excluded |
| `data/` | No | Downloaded datasets go here |
| `releases/` | No | CI-built packages |
| `logs/` | No | Runtime log files |
| `target/` | No | Rust build output |

### .gitkeep Files

Empty `.gitkeep` files preserve directory structure in git while allowing the folders to remain empty initially:

```bash
# Create folder structure
touch model/.gitkeep
touch data/.gitkeep
touch releases/.gitkeep
touch logs/.gitkeep

git add model/.gitkeep data/.gitkeep releases/.gitkeep logs/.gitkeep
git commit -m "Add directory structure with .gitkeep"
```

### .gitignore

The `.gitignore` is configured to:
1. Exclude all build artifacts
2. **Only allow specific source files** in `src/` (the 4 binaries)
3. Exclude large model files (downloaded at runtime)
4. Exclude generated data files

```gitignore
# Rust Build Artifacts
target/
**/*.rs.bk
Cargo.lock

# Source Folder - Only Main Binaries
# This ensures only the 4 binary files are tracked
src/*
!src/main.rs
!src/autonomous.rs
!src/feeder.rs
!src/feeder_conceptnet.rs

# Models (large files - download at runtime)
model/*.onnx
model/*.bin

# Generated data (runtime artifacts)
manifold.json
consciousness.json
*.log

# IDE
.idea/
.vscode/
*.swp
*.swo

# OS
.DS_Store
Thumbs.db

# Temporary
*.tmp
*.bak
data/*.csv
data/*.gz
```

**Note:** The `src/*` pattern excludes all files in the source directory, then `!src/main.rs` etc. explicitly include only the binary source files. If you add new shared modules (e.g., `src/common.rs`), you must add them to `.gitignore`:

```gitignore
src/*
!src/main.rs
!src/autonomous.rs
!src/feeder.rs
!src/feeder_conceptnet.rs
!src/common.rs  # <-- Add new modules here
```

### Git LFS for Models (Optional)

If you want to include models in the repository:

```bash
# Install Git LFS
git lfs install

# Track large model files
git lfs track "model/*.onnx"
git lfs track "model/*.bin"

# Commit .gitattributes
git add .gitattributes
git commit -m "Track models with Git LFS"
```

---

## GitHub Actions Workflow

Create `.github/workflows/ci.yml`:

```yaml
name: CI

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  CARGO_TERM_COLOR: always
  ONNXRUNTIME_VERSION: "1.24.2"

jobs:
  # Build and test on multiple platforms
  build:
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
        include:
          - os: ubuntu-latest
            target: x86_64-unknown-linux-gnu
            binary: ghost
          - os: windows-latest
            target: x86_64-pc-windows-msvc
            binary: ghost.exe
          - os: macos-latest
            target: x86_64-apple-darwin
            binary: ghost

    runs-on: ${{ matrix.os }}

    steps:
    - uses: actions/checkout@v4

    - name: Install Rust
      uses: dtolnay/rust-action@stable
      with:
        targets: ${{ matrix.target }}

    # Install ONNX Runtime on Ubuntu
    - name: Install ONNX Runtime (Ubuntu)
      if: matrix.os == 'ubuntu-latest'
      run: |
        wget -q https://github.com/microsoft/onnxruntime/releases/download/v${{ env.ONNXRUNTIME_VERSION }}/onnxruntime-linux-x64-${{ env.ONNXRUNTIME_VERSION }}.tgz
        tar -xzf onnxruntime-linux-x64-${{ env.ONNXRUNTIME_VERSION }}.tgz
        sudo cp onnxruntime-linux-x64-${{ env.ONNXRUNTIME_VERSION }}/lib/libonnxruntime.so* /usr/local/lib/
        sudo ldconfig

    # Install ONNX Runtime on macOS
    - name: Install ONNX Runtime (macOS)
      if: matrix.os == 'macos-latest'
      run: |
        wget -q https://github.com/microsoft/onnxruntime/releases/download/v${{ env.ONNXRUNTIME_VERSION }}/onnxruntime-osx-x86_64-${{ env.ONNXRUNTIME_VERSION }}.tgz
        tar -xzf onnxruntime-osx-x86_64-${{ env.ONNXRUNTIME_VERSION }}.tgz
        sudo cp onnxruntime-osx-x86_64-${{ env.ONNXRUNTIME_VERSION }}/lib/libonnxruntime.*.dylib /usr/local/lib/

    # Download ONNX Runtime on Windows
    - name: Download ONNX Runtime (Windows)
      if: matrix.os == 'windows-latest'
      run: |
        Invoke-WebRequest -Uri "https://github.com/microsoft/onnxruntime/releases/download/v${{ env.ONNXRUNTIME_VERSION }}/onnxruntime-win-x64-${{ env.ONNXRUNTIME_VERSION }}.zip" -OutFile "onnxruntime.zip"
        Expand-Archive -Path "onnxruntime.zip" -DestinationPath "onnxruntime"
        Copy-Item "onnxruntime/onnxruntime-win-x64-${{ env.ONNXRUNTIME_VERSION }}/lib/onnxruntime.dll" -Destination "."

    - name: Build
      run: cargo build --release --target ${{ matrix.target }}
      env:
        ORT_DYLIB_PATH: ${{ matrix.os == 'windows-latest' && '.\onnxruntime.dll' || '' }}

    - name: Run tests
      run: cargo test --target ${{ matrix.target }}

    # Upload artifacts for release job
    - name: Upload artifacts
      uses: actions/upload-artifact@v4
      with:
        name: binaries-${{ matrix.os }}
        path: |
          target/release/ghost${{ matrix.os == 'windows-latest' && '.exe' || '' }}
          target/release/autonomous${{ matrix.os == 'windows-latest' && '.exe' || '' }}
          target/release/feeder${{ matrix.os == 'windows-latest' && '.exe' || '' }}
          target/release/feeder_conceptnet${{ matrix.os == 'windows-latest' && '.exe' || '' }}
          ${{ matrix.os == 'windows-latest' && 'onnxruntime.dll' || '' }}
```

Create `.github/workflows/release.yml`:

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'
  workflow_dispatch:
    inputs:
      version:
        description: 'Version number (e.g., 4.5.0)'
        required: true
        type: string

env:
  ONNXRUNTIME_VERSION: "1.24.2"

jobs:
  # Create GitHub Release
  create-release:
    runs-on: ubuntu-latest
    outputs:
      upload_url: ${{ steps.create_release.outputs.upload_url }}
      version: ${{ steps.get_version.outputs.version }}
    steps:
    - uses: actions/checkout@v4

    - name: Get version
      id: get_version
      run: |
        if [ "${{ github.event_name }}" = "workflow_dispatch" ]; then
          echo "version=${{ github.event.inputs.version }}" >> $GITHUB_OUTPUT
        else
          echo "version=${GITHUB_REF#refs/tags/v}" >> $GITHUB_OUTPUT
        fi

    - name: Create Release
      id: create_release
      uses: actions/create-release@v1
      env:
        GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
      with:
        tag_name: ${{ github.event_name == 'workflow_dispatch' && format('v{0}', github.event.inputs.version) || github.ref }}
        release_name: GHOST v${{ steps.get_version.outputs.version }}
        draft: false
        prerelease: false
        body: |
          ## GHOST v${{ steps.get_version.outputs.version }}

          ### Binaries
          - `ghost` - Interactive interface
          - `autonomous` - Autonomous consciousness process
          - `feeder` - Generic dataset import
          - `feeder_conceptnet` - ConceptNet bulk importer

          ### Quick Start
          1. Download the appropriate archive for your platform
          2. Extract and run `ghost` (or `ghost.exe` on Windows)
          3. For autonomous mode, run `autonomous --speed 2.0` in a separate terminal

          ### What's New
          See CHANGELOG.md for details.

  # Build for Windows
  build-windows:
    needs: create-release
    runs-on: windows-latest
    steps:
    - uses: actions/checkout@v4

    - name: Install Rust
      uses: dtolnay/rust-action@stable

    - name: Download ONNX Runtime
      run: |
        Invoke-WebRequest -Uri "https://github.com/microsoft/onnxruntime/releases/download/v${{ env.ONNXRUNTIME_VERSION }}/onnxruntime-win-x64-${{ env.ONNXRUNTIME_VERSION }}.zip" -OutFile "onnxruntime.zip"
        Expand-Archive -Path "onnxruntime.zip" -DestinationPath "onnxruntime"
        Copy-Item "onnxruntime/onnxruntime-win-x64-${{ env.ONNXRUNTIME_VERSION }}/lib/onnxruntime.dll" -Destination "."
        Copy-Item "onnxruntime.dll" -Destination "target/release/onnxruntime.dll"

    - name: Build
      run: cargo build --release
      env:
        ORT_DYLIB_PATH: ".\onnxruntime.dll"

    - name: Package
      run: |
        $version = "${{ needs.create-release.outputs.version }}"
        $folder = "ghost-ai-v$version-windows"
        New-Item -ItemType Directory -Force -Path $folder
        Copy-Item "target/release/ghost.exe" $folder
        Copy-Item "target/release/autonomous.exe" $folder
        Copy-Item "target/release/feeder.exe" $folder
        Copy-Item "target/release/feeder_conceptnet.exe" $folder
        Copy-Item "onnxruntime.dll" $folder
        Copy-Item "README.md" $folder
        Copy-Item "SETUP.md" $folder
        Compress-Archive -Path $folder -DestinationPath "$folder.zip" -Force

    - name: Upload Release Asset
      uses: actions/upload-release-asset@v1
      env:
        GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
      with:
        upload_url: ${{ needs.create-release.outputs.upload_url }}
        asset_path: ./ghost-ai-v${{ needs.create-release.outputs.version }}-windows.zip
        asset_name: ghost-ai-v${{ needs.create-release.outputs.version }}-windows.zip
        asset_content_type: application/zip

  # Build for Linux
  build-linux:
    needs: create-release
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4

    - name: Install Rust
      uses: dtolnay/rust-action@stable

    - name: Install ONNX Runtime
      run: |
        wget -q https://github.com/microsoft/onnxruntime/releases/download/v${{ env.ONNXRUNTIME_VERSION }}/onnxruntime-linux-x64-${{ env.ONNXRUNTIME_VERSION }}.tgz
        tar -xzf onnxruntime-linux-x64-${{ env.ONNXRUNTIME_VERSION }}.tgz
        sudo cp onnxruntime-linux-x64-${{ env.ONNXRUNTIME_VERSION }}/lib/libonnxruntime.so* /usr/local/lib/
        sudo ldconfig

    - name: Build
      run: cargo build --release

    - name: Package
      run: |
        VERSION="${{ needs.create-release.outputs.version }}"
        FOLDER="ghost-ai-v${VERSION}-linux"
        mkdir -p "$FOLDER"
        cp target/release/ghost "$FOLDER/"
        cp target/release/autonomous "$FOLDER/"
        cp target/release/feeder "$FOLDER/"
        cp target/release/feeder_conceptnet "$FOLDER/"
        cp README.md "$FOLDER/"
        cp SETUP.md "$FOLDER/"
        tar -czf "${FOLDER}.tar.gz" "$FOLDER"

    - name: Upload Release Asset
      uses: actions/upload-release-asset@v1
      env:
        GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
      with:
        upload_url: ${{ needs.create-release.outputs.upload_url }}
        asset_path: ./ghost-ai-v${{ needs.create-release.outputs.version }}-linux.tar.gz
        asset_name: ghost-ai-v${{ needs.create-release.outputs.version }}-linux.tar.gz
        asset_content_type: application/gzip

  # Build for macOS
  build-macos:
    needs: create-release
    runs-on: macos-latest
    steps:
    - uses: actions/checkout@v4

    - name: Install Rust
      uses: dtolnay/rust-action@stable

    - name: Install ONNX Runtime
      run: |
        wget -q https://github.com/microsoft/onnxruntime/releases/download/v${{ env.ONNXRUNTIME_VERSION }}/onnxruntime-osx-x86_64-${{ env.ONNXRUNTIME_VERSION }}.tgz
        tar -xzf onnxruntime-osx-x86_64-${{ env.ONNXRUNTIME_VERSION }}.tgz
        sudo cp onnxruntime-osx-x86_64-${{ env.ONNXRUNTIME_VERSION }}/lib/libonnxruntime.*.dylib /usr/local/lib/

    - name: Build
      run: cargo build --release

    - name: Package
      run: |
        VERSION="${{ needs.create-release.outputs.version }}"
        FOLDER="ghost-ai-v${VERSION}-macos"
        mkdir -p "$FOLDER"
        cp target/release/ghost "$FOLDER/"
        cp target/release/autonomous "$FOLDER/"
        cp target/release/feeder "$FOLDER/"
        cp target/release/feeder_conceptnet "$FOLDER/"
        cp README.md "$FOLDER/"
        cp SETUP.md "$FOLDER/"
        tar -czf "${FOLDER}.tar.gz" "$FOLDER"

    - name: Upload Release Asset
      uses: actions/upload-release-asset@v1
      env:
        GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
      with:
        upload_url: ${{ needs.create-release.outputs.upload_url }}
        asset_path: ./ghost-ai-v${{ needs.create-release.outputs.version }}-macos.tar.gz
        asset_name: ghost-ai-v${{ needs.create-release.outputs.version }}-macos.tar.gz
        asset_content_type: application/gzip
```

---

## Release Process

### Method 1: Automated via Git Tag

```bash
# 1. Update version in Cargo.toml
# 2. Update CHANGELOG.md
# 3. Commit changes
git add Cargo.toml CHANGELOG.md
git commit -m "Bump version to 4.6.0"

# 4. Create and push tag
git tag -a v4.6.0 -m "Release version 4.6.0"
git push origin v4.6.0

# GitHub Actions automatically builds and creates release
```

### Method 2: Manual via GitHub UI

1. Go to **Actions** tab → **Release** workflow
2. Click **Run workflow**
3. Enter version number (e.g., `4.6.0`)
4. Click **Run workflow**

### Method 3: Manual via GitHub Releases

1. Go to **Releases** → **Draft a new release**
2. Click **Choose a tag** → Create new tag (e.g., `v4.6.0`)
3. Fill in release notes
4. Attach binaries manually (drag and drop)
5. Click **Publish release**

---

## Version Management

### Semantic Versioning

GHOST follows [Semantic Versioning](https://semver.org/):

- **MAJOR**: Breaking changes (e.g., manifold format change)
- **MINOR**: New features (e.g., new consciousness state)
- **PATCH**: Bug fixes (e.g., memory leak)

Example: `4.5.0` → `4.6.0` (new feature) → `4.6.1` (bugfix) → `5.0.0` (breaking)

### Version Update Checklist

```markdown
## Pre-Release
- [ ] Update version in `Cargo.toml`
- [ ] Update `Cargo.lock` (cargo update)
- [ ] Update CHANGELOG.md
- [ ] Update version references in README.md
- [ ] Run full test suite: `cargo test --release`
- [ ] Test all 4 binaries locally
- [ ] Test autonomous for 100+ cycles
- [ ] Test feeder with sample dataset

## Release
- [ ] Commit: "Release vX.Y.Z"
- [ ] Tag: `git tag -a vX.Y.Z -m "Release vX.Y.Z"`
- [ ] Push: `git push origin vX.Y.Z`
- [ ] Verify GitHub Actions completes successfully
- [ ] Verify all 3 platform assets are uploaded
- [ ] Test downloaded release on clean VM

## Post-Release
- [ ] Close associated GitHub issues
- [ ] Update documentation site (if applicable)
- [ ] Announce (Twitter, Discord, etc.)
```

### CHANGELOG.md Template

```markdown
# Changelog

All notable changes to GHOST will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- New consciousness state: CONTEMPLATION
- Support for GPT-4 embeddings

### Changed
- Improved dream synthesis algorithm

### Fixed
- Memory leak in autonomous mode

## [4.5.0] - 2026-04-20

### Added
- Autonomous consciousness process with 6 states
- ConceptNet-specific feeder with pre-filtering
- Stream of consciousness logging

### Changed
- Updated ONNX Runtime to 1.24.2
- Improved encoding performance by 20%

### Fixed
- Deadlock in ghost state modulation
- Checkpoint corruption on interrupt

[4.5.0]: https://github.com/yourusername/ghost-ai/releases/tag/v4.5.0
```

---

## Troubleshooting

### GitHub Actions Failures

#### Windows Build Fails: "onnxruntime.dll not found"

**Cause**: DLL not copied to correct location

**Fix**: Ensure workflow downloads and copies DLL:
```yaml
- name: Download ONNX Runtime
  run: |
    Invoke-WebRequest -Uri "..." -OutFile "onnxruntime.zip"
    Expand-Archive -Path "onnxruntime.zip" -DestinationPath "onnxruntime"
    Copy-Item "onnxruntime/.../onnxruntime.dll" -Destination "."
    Copy-Item "onnxruntime.dll" -Destination "target/release/onnxruntime.dll"
```

#### Linux Build Fails: "libonnxruntime.so not found"

**Cause**: Library path not set correctly

**Fix**: Verify `ldconfig` is run after copy:
```yaml
- run: |
    sudo cp .../libonnxruntime.so* /usr/local/lib/
    sudo ldconfig
```

#### macOS Build Fails: Code Signing

**Cause**: macOS requires code signing for binaries

**Fix**: For public releases, you may need to:
1. Join Apple Developer Program ($99/year)
2. Set up code signing certificates
3. Or distribute unsigned with user instructions to bypass Gatekeeper

For testing/development, users can run:
```bash
xattr -cr ./ghost  # Remove quarantine attributes
```

#### Release Upload Fails

**Cause**: Upload URL not passed correctly between jobs

**Fix**: Ensure `needs.create-release.outputs.upload_url` is used:
```yaml
build-windows:
  needs: create-release
  steps:
    - uses: actions/upload-release-asset@v1
      with:
        upload_url: ${{ needs.create-release.outputs.upload_url }}
```

### Release Management

#### Forgot to Update Version

If you tag but forget to update `Cargo.toml`:

```bash
# Delete local and remote tag
git tag -d v4.5.0
git push --delete origin v4.5.0

# Update version, commit
cargo set-version 4.5.0  # requires cargo-edit
git add Cargo.toml
git commit -m "Bump version to 4.5.0"

# Re-tag and push
git tag -a v4.5.0 -m "Release v4.5.0"
git push origin v4.5.0
```

#### Need to Re-release Same Version

If a release is broken and you need to re-release:

1. Delete the GitHub Release (keep the tag)
2. Re-run the Release workflow manually
3. Or delete and recreate the tag:

```bash
git push --delete origin v4.5.0
git tag -d v4.5.0
git tag -a v4.5.0 -m "Release v4.5.0 (rebuild)"
git push origin v4.5.0
```

---

## Advanced Configuration

### Matrix Builds for Multiple Architectures

Extend the workflow to build for ARM (Apple Silicon, Raspberry Pi):

```yaml
strategy:
  matrix:
    include:
      # Windows x64
      - os: windows-latest
        target: x86_64-pc-windows-msvc
        arch: x64
      # Linux x64
      - os: ubuntu-latest
        target: x86_64-unknown-linux-gnu
        arch: x64
      # macOS x64
      - os: macos-latest
        target: x86_64-apple-darwin
        arch: x64
      # macOS ARM (M1/M2)
      - os: macos-latest
        target: aarch64-apple-darwin
        arch: arm64
```

### Caching for Faster Builds

Add caching to reduce build times:

```yaml
- name: Cache cargo registry
  uses: actions/cache@v4
  with:
    path: ~/.cargo/registry
    key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}

- name: Cache cargo build
  uses: actions/cache@v4
  with:
    path: target
    key: ${{ runner.os }}-cargo-build-${{ hashFiles('**/Cargo.lock') }}
```

### Pre-release Versions

For beta/alpha releases:

```bash
# Create pre-release tag
git tag -a v4.6.0-beta.1 -m "Beta 1 for v4.6.0"
git push origin v4.6.0-beta.1
```

GitHub Actions will create the release. Mark it as pre-release in the GitHub UI.

---

## Quick Reference

| Task | Command |
|------|---------|
| Trigger release | `git push origin v4.5.0` |
| Manual release | Actions → Release → Run workflow |
| Check status | Actions tab → Latest workflow run |
| Download artifacts | Release page → Assets section |
| Delete release | `git push --delete origin v4.5.0` |

---

## Resources

- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [Cargo Release Guide](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [Semantic Versioning](https://semver.org/)
- [Keep a Changelog](https://keepachangelog.com/)
