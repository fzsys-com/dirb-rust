//! dirb-rust: Classic directory brute forcer.

mod cli;
mod scanner;
mod wordlist;
mod output;

use clap::Parser;
use cli::Args;

#[tokio::main]
async fn main() {
    let args = Args::parse();
    
    let words = match &args.wordlist {
        Some(path) => wordlist::load_words(path).unwrap_or_else(|e| {
            eprintln!("Failed to load wordlist: {}", e);
            std::process::exit(1);
        }),
        None => wordlist::default_wordlist(),
    };
    
    let scanner = scanner::DirbScanner::new(
        args.url.clone(),
        args.threads,
        args.timeout,
        args.user_agent,
        args.skip_codes,
    );
    
    let results = scanner.brute(words).await;
    
    if args.json {
        println!("{}", output::format_json(&results));
    } else {
        println!("{}", output::format_text(&results));
    }
}
