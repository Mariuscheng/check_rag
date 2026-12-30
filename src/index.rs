use crate::tokenizer::tokenize;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Document {
    pub id: usize,
    pub source: String, // 來源檔名
    pub text: String,   // 這塊的原文
    pub length: usize,  // token 數量
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    pub doc_id: usize,
    pub source: String,
    pub text: String,
    pub score: f64,
}

pub struct InvertedIndex {
    docs: Vec<Document>,
    // 詞彙 -> (文件 ID -> 出現次數)
    postings: HashMap<String, HashMap<usize, usize>>,
    total_tokens: usize,
}

impl InvertedIndex {
    pub fn new() -> Self {
        Self {
            total_tokens: 0,
            postings: HashMap::new(),
            docs: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.docs.len()
    }

    pub fn add_document(&mut self, source: String, text: String) -> usize {
        // 1. 用 tokenize(&text) 拿到 tokens
        let tokens = tokenize(&text);
        // 2. let doc_id = self.docs.len();
        //    let length = tokens.len();
        let doc_id = self.docs.len();
        let length = tokens.len();
        // 3. 把 length 加進 self.total_tokens（提示：+=）
        self.total_tokens += length;
        // 4. 用 for token in tokens { ... } 更新 self.postings：
        //    *self.postings.entry(token).or_default().entry(doc_id).or_insert(0) += 1;
        for token in tokens {
            *self
                .postings
                .entry(token)
                .or_default()
                .entry(doc_id)
                .or_insert(0) += 1;
        }
        // 5. 建立 Document { id: doc_id, source, text, length }，push 進 self.docs
        self.docs.push(Document {
            id: doc_id,
            source,
            text,
            length,
        });
        // 6. 回傳 doc_id（記得最後一行不加分號就是 return！）
        return doc_id;
    }

    pub fn search(&self, query: &str, top_k: usize) -> Vec<SearchResult> {
        if self.docs.is_empty() || top_k == 0 || self.total_tokens == 0 {
            return vec![];
        }

        let query_tokens = tokenize(query);
        if query_tokens.is_empty() {
            return vec![];
        }

        let n = self.docs.len() as f64;
        let avgdl = self.total_tokens as f64 / n;
        let k1 = 1.5_f64;
        let b = 0.75_f64;
        let mut scores = vec![0.0_f64; self.docs.len()];

        for term in query_tokens {
            if let Some(doc_freqs) = self.postings.get(&term) {
                let df = doc_freqs.len() as f64;
                let idf = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();

                for (&doc_id, &tf) in doc_freqs {
                    let dl = self.docs[doc_id].length as f64;
                    let tf = tf as f64;
                    let numerator = tf * (k1 + 1.0);
                    let denominator = tf + k1 * (1.0 - b + b * (dl / avgdl));
                    let score = idf * (numerator / denominator);
                    scores[doc_id] += score;
                }
            }
        }

        let mut ranked: Vec<(usize, f64)> = scores
            .into_iter()
            .enumerate()
            .filter(|&(_, score)| score > 0.0)
            .collect();

        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.truncate(top_k);

        ranked
            .into_iter()
            .map(|(doc_id, score)| {
                let doc = &self.docs[doc_id];
                SearchResult {
                    doc_id: doc.id,
                    source: doc.source.clone(),
                    text: doc.text.clone(),
                    score,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_more_relevant_document_first() {
        let mut index = InvertedIndex::new();
        index.add_document("a.md".into(), "rust is fast".into());
        index.add_document("b.md".into(), "python is fun".into());
        index.add_document("c.md".into(), "rust pyo3 binding for python".into());
        let results = index.search("rust pyo3", 2);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].source, "c.md");
        assert!(results[0].score > results[1].score);
    }

    #[test]
    fn searches_chinese_and_english_text() {
        let mut index = InvertedIndex::new();
        index.add_document("doc1.md".into(), "用 Rust 建立極速搜尋引擎".into());
        index.add_document("doc2.md".into(), "今天晚餐想吃拉麵".into());
        let results = index.search("搜尋 引擎", 2);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source, "doc1.md");
    }

    #[test]
    fn handles_empty_and_no_match_queries() {
        let mut index = InvertedIndex::new();
        assert!(index.search("rust", 5).is_empty());
        index.add_document("doc1.md".into(), "rust search engine".into());
        assert!(index.search("java", 5).is_empty());
        assert!(index.search("", 5).is_empty());
        assert!(index.search("rust", 0).is_empty());
    }
}
