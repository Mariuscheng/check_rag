import random
import tempfile
import time
from pathlib import Path
from collections import defaultdict

import re
import math

import check_rag

SENTENCES = [
    "Rust provides memory safety and fearless concurrency for high performance systems.",
    "PyO3 lets Python call native Rust code without subprocess overhead.",
    "BM25 ranks search results using term frequency and inverse document frequency.",
    "FastAPI builds modern Python web APIs with automatic OpenAPI documentation.",
    "用 Rust 搭配 Python 打造極速本地文件搜尋與分塊引擎非常適合 RAG 應用。",
]

TOKEN_RE = re.compile(r"[a-z0-9]+|[\u4e00-\u9fff]")

def py_tokenize(text: str) -> list[str]:
    return TOKEN_RE.findall(text.lower())


def py_chunk_text(text: str, chunk_size: int, overlap: int) -> list[str]:
    if not text.strip():
        return []
    if len(text) <= chunk_size:
        return [text]
    step = chunk_size - overlap
    chunks = []
    start = 0
    while True:
        end = min(start + chunk_size, len(text))
        chunks.append(text[start:end])
        if end == len(text):
            break
        start += step
    return chunks


def generate_corpus(root: Path, num_files: int = 500) -> None:
    rng = random.Random(42)
    for i in range(num_files):
        lines = [rng.choice(SENTENCES) for _ in range(40)]
        (root / f"doc_{i}.md").write_text("\n".join(lines), encoding="utf-8", newline="\n")

class PurePythonSearchEngine:
    def __init__(self, chunk_size: int = 500, overlap: int = 50):
        self.chunk_size = chunk_size
        self.overlap = overlap
        self.docs: list[tuple[str, str, int]] = []  # (source, text, length)
        self.postings: dict[str, dict[int, int]] = defaultdict(dict)
        self.total_tokens = 0

    def add_document(self, source: str, text: str) -> int:
        tokens = py_tokenize(text)
        doc_id = len(self.docs)
        self.total_tokens += len(tokens)
        for token in tokens:
            self.postings[token][doc_id] = self.postings[token].get(doc_id, 0) + 1
        self.docs.append((source, text, len(tokens)))
        return doc_id

    def index_directory(self, root_dir: str) -> int:
        total = 0
        for path in Path(root_dir).rglob("*.md"):
            content = path.read_text(encoding="utf-8")
            for chunk in py_chunk_text(content, self.chunk_size, self.overlap):
                self.add_document(str(path), chunk)
                total += 1
        return total

    def search(self, query: str, top_k: int = 5) -> list[tuple[str, float]]:
        n = len(self.docs)
        if n == 0 or top_k == 0 or self.total_tokens == 0:
            return []
        query_tokens = py_tokenize(query)
        avgdl = self.total_tokens / n
        k1, b = 1.5, 0.75
        scores: dict[int, float] = defaultdict(float)

        for term in query_tokens:
            doc_freqs = self.postings.get(term)
            if not doc_freqs:
                continue
            df = len(doc_freqs)
            idf = math.log((n - df + 0.5) / (df + 0.5) + 1.0)
            for doc_id, tf in doc_freqs.items():
                dl = self.docs[doc_id][2]
                scores[doc_id] += idf * (tf * (k1 + 1.0)) / (tf + k1 * (1.0 - b + b * dl / avgdl))

        ranked = sorted(scores.items(), key=lambda x: (-x[1], x[0]))[:top_k]
        return [(self.docs[doc_id][0], score) for doc_id, score in ranked]

if __name__ == "__main__":
    queries = ["rust pyo3", "bm25 frequency", "fastapi python", "搜尋引擎 rag"] * 50

    with tempfile.TemporaryDirectory() as tmp:
        generate_corpus(Path(tmp), num_files=500)

        t0 = time.perf_counter()
        rs_engine = check_rag.SearchEngine(chunk_size=500, overlap=50)
        rs_chunks = rs_engine.index_directory(tmp)
        rs_index_ms = (time.perf_counter() - t0) * 1000

        t0 = time.perf_counter()
        py_engine = PurePythonSearchEngine(chunk_size=500, overlap=50)
        py_chunks = py_engine.index_directory(tmp)
        py_index_ms = (time.perf_counter() - t0) * 1000

        t0 = time.perf_counter()
        for q in queries:
            rs_engine.search(q, 5)
        rs_search_ms = (time.perf_counter() - t0) * 1000

        t0 = time.perf_counter()
        for q in queries:
            py_engine.search(q, 5)
        py_search_ms = (time.perf_counter() - t0) * 1000

        print(f"Chunks: Rust={rs_chunks}, Python={py_chunks}")
        print(f"Index 500 files : Python={py_index_ms:.1f} ms | Rust={rs_index_ms:.1f} ms | Speedup={py_index_ms / rs_index_ms:.1f}x")
        print(f"200 BM25 queries: Python={py_search_ms:.1f} ms | Rust={rs_search_ms:.1f} ms | Speedup={py_search_ms / rs_search_ms:.1f}x")