//! Output formatting.

use crate::scanner::DirResult;

pub fn format_text(results: &[DirResult]) -> String {
    let mut lines = Vec::new();
    
    if results.is_empty() {
        lines.push("Nothing found".to_string());
        return lines.join("\n");
    }
    
    for r in results {
        let size = r.size.map(|s| format!(" ({} bytes)", s)).unwrap_or_default();
        lines.push(format!("[{}] {}{}", r.status_code, r.path, size));
    }
    
    lines.join("\n")
}

pub fn format_json(results: &[DirResult]) -> String {
    serde_json::to_string_pretty(results).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_text_empty() {
        let text = format_text(&[]);
        assert!(text.contains("Nothing found"));
    }
}
