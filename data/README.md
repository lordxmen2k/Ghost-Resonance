# Data Folder

This folder is for datasets used with the GHOST feeders.

## Contents

Files in this directory are **not tracked by git** (see `.gitignore`). Download datasets here for local use.

## Recommended Datasets

### ConceptNet
- **Source**: https://conceptnet.io/downloads
- **File**: `conceptnet-assertions-5.7.0.csv.gz`
- **Size**: ~500MB compressed, ~10GB uncompressed
- **Usage**: `./target/release/feeder_conceptnet --file data/conceptnet-assertions-5.7.0.csv --limit 50000`

### SQuAD
- **Source**: https://rajpurkar.github.io/SQuAD-explorer/
- **Format**: JSON
- **Usage**: `./target/release/feeder --dataset squad --file data/train-v2.0.json`

### Custom Datasets
Place any CSV, JSON, or TSV files here and use the generic feeder:
```bash
./target/release/feeder --file data/mydata.csv
```

## Notes

- Large files are excluded from git
- The `feeder` tools will process files from this directory
- Checkpoints and temporary files during import are also excluded
