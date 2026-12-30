use crate::chunker::chunk_text;
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

const IGNORED_DIRS: &[&str] = &[".git", "target", ".venv", "node_modules", "__pycache__"];

fn is_not_ignored(entry: &DirEntry) -> bool {
    if entry.file_type().is_dir() {
        let name = entry.file_name().to_string_lossy();
        return !IGNORED_DIRS.contains(&name.as_ref());
    }
    true
}

pub fn load_and_chunk_directory(
    root: &Path,
    extensions: &[String],
    chunk_size: usize,
    overlap: usize,
) -> Result<Vec<(String, Vec<String>)>, String> {
    if !root.exists() {
        return Err(format!("Directory does not exist: {}", root.display()));
    }

    if chunk_size == 0 || overlap >= chunk_size {
        return Err("chunk_size must be > 0 and overlap < chunk_size".to_string());
    }

    let allowed_exts: Vec<String> = extensions
        .iter()
        .map(|e| e.trim_start_matches('.').to_ascii_lowercase())
        .collect();

    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in WalkDir::new(root)
        .into_iter()
        .filter_entry(is_not_ignored)
        .flatten()
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if allowed_exts.is_empty() {
            paths.push(path.to_path_buf());
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if allowed_exts.contains(&ext.to_ascii_lowercase()) {
                paths.push(path.to_path_buf());
            }
        }
    }

    let results: Vec<(String, Vec<String>)> = paths
        .par_iter()
        .filter_map(|path| {
            let content = fs::read_to_string(path).ok()?;
            let chunks = chunk_text(&content, chunk_size, overlap).ok()?;
            Some((path.to_string_lossy().to_string(), chunks))
        })
        .collect();

    Ok(results)
}
