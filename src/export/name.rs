//! Output file names: template expansion and filesystem-safe names.

use std::path::Path;

pub const DEFAULT_EXPORT_NAME: &str = "{book}_{page:03}";

/// The value used by `{book}`: the archive stem or the image folder name.
pub fn book_name(path: &Path, is_directory: bool) -> String {
    if is_directory {
        path.file_name()
    } else {
        path.file_stem()
    }
    .and_then(|value| value.to_str())
    .unwrap_or("book")
    .to_string()
}

/// The page extension, or `img` for entries without one.
pub fn extension(page_name: &str) -> &str {
    Path::new(page_name)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("img")
}

/// The sanitized output stem for one page. `page` is one-based.
pub fn page_file_stem(template: &str, book: &str, page: usize, page_name: &str) -> String {
    let name = Path::new(page_name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("page");
    sanitize_filename(&expand_name(template, book, page, name))
}

pub fn expand_name(template: &str, book: &str, page: usize, name: &str) -> String {
    let mut output = String::new();
    let mut rest = template;

    while let Some(start) = rest.find('{') {
        output.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            output.push('{');
            rest = after;
            continue;
        };
        let key = &after[..end];
        match key {
            "book" => output.push_str(book),
            "page" => output.push_str(&page.to_string()),
            "name" => output.push_str(name),
            _ if key.starts_with("page:") => {
                if let Some(width) = page_width(&key[5..]) {
                    output.push_str(&format!("{page:0width$}"));
                } else {
                    output.push('{');
                    output.push_str(key);
                    output.push('}');
                }
            }
            _ => {
                output.push('{');
                output.push_str(key);
                output.push('}');
            }
        }
        rest = &after[end + 1..];
    }
    output.push_str(rest);
    output
}

fn page_width(spec: &str) -> Option<usize> {
    if spec.is_empty() {
        return None;
    }
    let width = if spec.chars().all(|c| c == '0') {
        spec.len()
    } else {
        spec.parse().ok()?
    };
    Some(width.min(20))
}

pub fn sanitize_filename(name: &str) -> String {
    let mut sanitized: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();

    sanitized = sanitized.trim_end_matches([' ', '.']).to_string();
    if sanitized.is_empty() {
        sanitized.push_str("page");
    }

    let stem = sanitized
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    const RESERVED: &[&str] = &[
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    if RESERVED.contains(&stem.as_str()) {
        sanitized.insert(0, '_');
    }

    sanitized.chars().take(200).collect()
}
