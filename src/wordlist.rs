//! Wordlist loading.

use std::fs;

pub fn load_words(path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let words: Vec<String> = content
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    
    if words.is_empty() {
        return Err("Empty wordlist".into());
    }
    
    Ok(words)
}

pub fn default_wordlist() -> Vec<String> {
    let words: Vec<&str> = vec![
        "admin", "administrator", "login", "index", "test", "dev",
        "api", "wp-admin", "wp-login", "phpmyadmin", "config",
        "database", "backup", "old", "new", "temp", "cache",
        "upload", "files", "data", "assets", "static", "css",
        "js", "images", "fonts", "favicon", "robots", "sitemap",
        "modules", "include", "lib", "vendor", "git", ".git",
        ".env", ".htaccess", "wp-config", "settings", "profile",
        "account", "user", "password", "secret", "token", "key",
        "cert", "ssl", "auth", "session", "cookie", "admin.php",
        "index.php", "main.php", "home.php", "default.php",
        "console", "manage", "adminer", "test.php", "info.php",
        "a.php", "b.php", "c.php", "d.php", "e.php", "f.php",
        "g.php", "h.php", "i.php", "j.php", "k.php", "l.php",
        "m.php", "n.php", "o.php", "p.php", "q.php", "r.php",
        "s.php", "t.php", "u.php", "v.php", "w.php", "x.php",
        "y.php", "z.php", "0.php", "1.php", "2.php", "3.php",
        "4.php", "5.php", "6.php", "7.php", "8.php", "9.php",
    ];
    words.into_iter().map(|w| w.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_wordlist() {
        let words = default_wordlist();
        assert!(words.len() > 50);
    }
}
