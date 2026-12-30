pub fn chunk_text(text: &str, chunk_size: usize, overlap: usize) -> Result<Vec<String>, String> {
    if chunk_size == 0 {
        return Err("chunk_size must be greater than 0".to_string());
    }

    if overlap >= chunk_size {
        return Err("overlap must smaller than chunk_size".to_string());
    }

    if text.trim().is_empty() {
        return Ok(vec![]);
    }

    let chars: Vec<char> = text.chars().collect();

    if chars.len() <= chunk_size {
        return Ok(vec![text.to_string()]);
    }

    let step = chunk_size - overlap;
    let mut chunks = Vec::new();
    let mut start = 0;

    loop {
        let end = (start + chunk_size).min(chars.len());

        let chunk: String = chars[start..end].iter().collect();
        chunks.push(chunk);

        if end == chars.len() {
            break;
        }

        start += step;
    }

    Ok(chunks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_english_text_with_overlap() {
        let result = chunk_text("abcdefghij", 4, 1);

        assert_eq!(
            result,
            Ok(vec![
                "abcd".to_string(),
                "defg".to_string(),
                "ghij".to_string(),
            ])
        );
    }

    #[test]
    fn chunks_chinese_and_emoji_without_panic() {
        let result = chunk_text("你好😀世界", 3, 1);

        assert_eq!(
            result,
            Ok(vec!["你好😀".to_string(), "😀世界".to_string(),])
        );
    }

    #[test]
    fn returns_short_text_as_one_chunk() {
        let result = chunk_text("你好", 4, 1);

        assert_eq!(result, Ok(vec!["你好".to_string()]));
    }

    #[test]
    fn returns_empty_vec_for_blank_text() {
        assert_eq!(chunk_text("", 4, 1), Ok(vec![]));
        assert_eq!(chunk_text("   \n\t", 4, 1), Ok(vec![]));
    }

    #[test]
    fn rejects_invalid_parameters() {
        assert!(chunk_text("abcdef", 0, 0).is_err());
        assert!(chunk_text("abcdef", 3, 3).is_err());
        assert!(chunk_text("abcdef", 3, 4).is_err());
    }
}
