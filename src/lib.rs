mod chunker;
mod index;
mod loader;
mod tokenizer;

use pyo3::prelude::*;

/// A Python module implemented in Rust.
#[pymodule]
mod check_rag {
    use pyo3::prelude::*;

    #[pyclass(name = "SearchResult", get_all, skip_from_py_object)]
    #[derive(Clone)]
    struct PySearchResult {
        doc_id: usize,
        source: String,
        text: String,
        score: f64,
    }

    #[pyclass]
    struct SearchEngine {
        index: crate::index::InvertedIndex,
        chunk_size: usize,
        overlap: usize,
    }

    #[pymethods]
    impl SearchEngine {
        // new、add_text、search、__len__ 這 4 個方法都放這對大括號裡面！
        #[new]
        #[pyo3(signature = (chunk_size = 500, overlap = 50))]
        fn new(chunk_size: usize, overlap: usize) -> PyResult<Self> {
            if chunk_size == 0 || overlap >= chunk_size {
                Err(pyo3::exceptions::PyValueError::new_err(
                    "chunk_size must be > 0 and overlap < chunk_size",
                ))
            } else {
                Ok(Self {
                    index: crate::index::InvertedIndex::new(),
                    chunk_size,
                    overlap,
                })
            }
        }

        #[pyo3(signature = (root_dir, extensions = None))]
        fn index_directory(
            &mut self,
            py: Python<'_>,
            root_dir: String,
            extensions: Option<Vec<String>>,
        ) -> PyResult<usize> {
            let exts = extensions
                .unwrap_or_else(|| vec!["md".into(), "txt".into(), "py".into(), "rs".into()]);
            let chunk_size = self.chunk_size;
            let overlap = self.overlap;

            // 面試亮點：py.detach() 會釋放 Python GIL，讓 Rust 的 rayon 全速多核跑！
            let loaded = py
                .detach(|| {
                    crate::loader::load_and_chunk_directory(
                        std::path::Path::new(&root_dir),
                        &exts,
                        chunk_size,
                        overlap,
                    )
                })
                .map_err(pyo3::exceptions::PyValueError::new_err)?;

            let mut total_chunks = 0;
            for (source, chunks) in loaded {
                for chunk in chunks {
                    self.index.add_document(source.clone(), chunk);
                    total_chunks += 1;
                }
            }
            Ok(total_chunks)
        }

        fn add_text(&mut self, source: String, text: String) -> PyResult<usize> {
            let chunks = crate::chunker::chunk_text(&text, self.chunk_size, self.overlap)
                .map_err(pyo3::exceptions::PyValueError::new_err)?;
            let count = chunks.len();
            for chunk in chunks {
                self.index.add_document(source.clone(), chunk);
            }
            Ok(count)
        }

        fn __len__(&self) -> usize {
            self.index.len()
        }

        #[pyo3(signature = (query, top_k = 5))]
        fn search(&self, query: &str, top_k: usize) -> Vec<PySearchResult> {
            let raw_results = self.index.search(query, top_k);
            let mut py_results = Vec::new();
            for r in raw_results {
                py_results.push(PySearchResult {
                    doc_id: r.doc_id,
                    source: r.source,
                    text: r.text,
                    score: r.score,
                });
            }
            py_results
        }
    }

    #[pyfunction]
    fn chunk_text(text: &str, chunk_size: usize, overlap: usize) -> PyResult<Vec<String>> {
        crate::chunker::chunk_text(text, chunk_size, overlap)
            .map_err(pyo3::exceptions::PyValueError::new_err)
    }
}
