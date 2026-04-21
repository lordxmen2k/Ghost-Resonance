# Model Folder

This folder contains the ONNX model and tokenizer for GHOST.

## Files

| File | Size | Source | Description |
|------|------|--------|-------------|
| `model.onnx` | ~90MB | HuggingFace | all-MiniLM-L6-v2 embedding model |
| `tokenizer.json` | ~460KB | HuggingFace | Tokenizer configuration |

## Download

Files download automatically on first run, or you can pre-download:

```bash
# Create directory
mkdir -p model

# Download model
curl -L -o model/model.onnx \
  "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/onnx/model.onnx"

# Download tokenizer
curl -L -o model/tokenizer.json \
  "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/tokenizer.json"
```

## Git LFS

Model files are excluded from git (see `.gitignore`). To track them:

```bash
# Install Git LFS
git lfs install

# Track large files
git lfs track "model/*.onnx"
git lfs track "model/*.bin"

# Commit .gitattributes
git add .gitattributes
git commit -m "Track models with Git LFS"
```

## Notes

- `model.onnx` is excluded from git (too large)
- `tokenizer.json` can be tracked in git (small config file)
- The application will download these automatically if missing
