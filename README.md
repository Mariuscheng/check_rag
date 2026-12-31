# check_rag

A high-performance local document chunking and BM25 full-text search engine built with **Rust (PyO3 + Rayon)** and exposed via a **Python FastAPI** service.

## Architecture

```mermaid
flowchart LR
    Client["Client / Swagger UI"] --> API["FastAPI (python/check_rag/api.py)"]
    API --> PyO3["PyO3 Binding (src/lib.rs)<br/>GIL released via py.detach()"]
    PyO3 --> Loader["Parallel Loader (src/loader.rs)<br/>walkdir + rayon"]
    Loader --> Chunker["UTF-8 Chunker (src/chunker.rs)"]
    PyO3 --> Index["BM25 Inverted Index (src/index.rs)"]
    Index --> Tokenizer["EN + CJK Tokenizer (src/tokenizer.rs)"]
```

## Key Features
- **UTF-8 Safe Sliding-Window Chunker**: Character-boundary chunking with configurable `chunk_size` and `overlap` (safe for Chinese & Emoji).
- **Bilingual Tokenizer**: Case-insensitive ASCII alphanumeric tokenization + CJK character segmentation.
- **BM25 Inverted Index**: Full-text relevance ranking with deterministic tie-breaking.
- **Parallel Directory Indexing**: Multi-core file scanning and chunking via `walkdir` + `rayon`, releasing Python's GIL (`py.detach()`) during heavy I/O and CPU work.
- **FastAPI REST Service**: App-factory pattern (`create_app()`), Pydantic validation, OpenAPI docs (`/docs`), and clean Rust-to-HTTP error mapping (`Result::Err` -> `ValueError` -> `400 Bad Request`).

## Benchmark: Pure Python vs Rust (Release)

Measured via `python benchmarks/bench_vs_python.py` on **500 Markdown files (3,381 chunks)** with identical chunking, tokenization, and BM25 scoring logic:

| Workload | Pure Python | Rust (`--release`) | Speedup |
| :--- | ---: | ---: | ---: |
| Index 500 files (3,381 chunks) | 199.7 ms | **65.4 ms** | **3.1x** |
| 200 BM25 queries (`top_k=5`) | 457.3 ms | **21.7 ms** | **21.1x** |

### Performance Optimization Note (1.5x -> 21.1x)
The initial Rust BM25 implementation took `295.5 ms` (`1.5x` vs Python). Profiling revealed two bottlenecks:
1. Cloning `source` and `text` strings for **all 3,381 matched chunks** before truncating to `top_k=5`.
2. Accumulating scores in a `HashMap<usize, f64>` despite dense `0..N` document IDs.

Switching to a dense `Vec<f64>` accumulator and lazily cloning strings **only for the top-K results** cut Rust query latency by **13.6x** (`295.5 ms` -> `21.7 ms`).

## Quickstart

```bash
uv venv
# Windows: .\.venv\Scripts\Activate.ps1
# Linux/macOS: source .venv/bin/activate

uv pip install maturin
maturin develop --uv --release --extras tests

# Start FastAPI server (Swagger UI at http://127.0.0.1:8000/docs)
uvicorn check_rag.api:app --reload
```

## API Endpoints
- `GET /health` — Service status and total indexed chunks
- `POST /documents` — Add and chunk a single document (`{"source": "a.md", "text": "..."}`)
- `POST /index` — Parallel-index a local directory (`{"root_dir": "."}`)
- `GET /search?q=bm25&top_k=5` — BM25 ranked search with latency telemetry (`elapsed_ms`)

## Running Tests & Benchmarks

```bash
cargo fmt --check
cargo test
pytest
python benchmarks/bench_vs_python.py
```