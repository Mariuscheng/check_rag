pub fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();

    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            current.push(ch.to_ascii_lowercase());
        } else {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }

            if ch.is_alphanumeric() {
                tokens.push(ch.to_lowercase().to_string());
            }
        }
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_english_and_punctuation() {
        assert_eq!(tokenize("Hello, Rust 2026!"), vec!["hello", "rust", "2026"],);
    }

    #[test]
    fn tokenizes_mixed_chinese_and_english() {
        assert_eq!(
            tokenize("用Rust寫RAG引擎！"),
            vec!["用", "rust", "寫", "rag", "引", "擎"]
        );
    }

    #[test]
    fn tokenizes_chinese() {
        assert_eq!(tokenize("你好 Rust"), vec!["你", "好", "rust"]);
    }

    #[test]
    fn tokenizes_sign() {
        assert!(tokenize("  ...!!!").is_empty());
        assert!(tokenize("").is_empty());
    }
}
