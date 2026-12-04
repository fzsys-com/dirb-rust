
use clap::Parser;

#[derive(Debug, Clone, Default, Parser)]
#[command(
    name = "dirb-rust",
    version,
    about = "Classic directory brute forcer — port of dirb (Ruby)"
)]
pub struct Args {
    /// Target URL
    #[arg(value_name = "URL")]
    pub url: String,

    /// Wordlist path
    #[arg(short, long)]
    pub wordlist: Option<String>,

    /// Extension filter
    #[arg(short, long)]
    pub extension: Option<String>,

    /// Concurrency
    #[arg(short, long, default_value_t = 10)]
    pub threads: usize,

    /// Timeout in seconds
    #[arg(long, default_value_t = 10)]
    pub timeout: u64,

    /// User agent
    #[arg(long)]
    pub user_agent: Option<String>,

    /// Output in JSON format
    #[arg(long)]
    pub json: bool,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Proxy
    #[arg(long)]
    pub proxy: Option<String>,

    /// Skip status codes
    #[arg(long)]
    pub skip_codes: Option<Vec<u16>>,
}
