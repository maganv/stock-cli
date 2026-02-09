use clap::Parser;
use yahoo_finance_api as yahoo;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use colored::*;
use time::OffsetDateTime;

#[derive(Parser)]
#[command(name = "stock-cli")]
#[command(about = "Fetch stock information from Yahoo Finance")]
struct Cli {
    /// Add a ticker to your watchlist
    #[arg(long)]
    add: Option<String>,
    
    /// Optionally specify a ticker to view (if not provided, shows all saved tickers)
    ticker: Option<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Config {
    tickers: Vec<String>,
}

impl Config {
    fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let path = Self::config_path()?;
        
        if !path.exists() {
            return Ok(Config::default());
        }
        
        let content = fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&content)?;
        Ok(config)
    }
    
    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::config_path()?;
        
        // Create parent directory if it doesn't exist
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }
    
    fn config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
        let home = dirs::home_dir()
            .ok_or("Could not find home directory")?;
        Ok(home.join(".config/stock-cli/tickers.json"))
    }
    
    fn add_ticker(&mut self, ticker: String) {
        if !self.tickers.contains(&ticker) {
            self.tickers.push(ticker);
        }
    }
}

async fn fetch_and_display(ticker: &str) -> Result<(), Box<dyn std::error::Error>> {
    let provider = yahoo::YahooConnector::new()?;
    
    // Get dates for last 2 days
    let end = OffsetDateTime::now_utc();
    let start = end - time::Duration::days(7); // Go back a week to ensure we get 2 trading days
    
    let response = provider.get_quote_history(ticker, start, end).await?;
    let quotes = response.quotes()?;
    
    if quotes.len() < 2 {
        return Err("Not enough historical data available".into());
    }
    
    // Latest quote and previous quote
    let current_quote = &quotes[quotes.len() - 1];
    let prev_quote = &quotes[quotes.len() - 2];
    
    let current = current_quote.close;
    let prev_close = prev_quote.close;
    let change = current - prev_close;
    let change_percent = (change / prev_close) * 100.0;
    
    // Format with colors
    let change_str = if change >= 0.0 {
        format!("+{:.2} SEK (+{:.2}%)", change, change_percent).green()
    } else {
        format!("{:.2} SEK ({:.2}%)", change, change_percent).red()
    };
    
    println!("\n{}", ticker.bold());
    println!("  Price:  {:.2} SEK", current);
    println!("  Change: {}", change_str);
    println!("  Volume: {}", current_quote.volume);
    
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();
    let mut config = Config::load()?;
    
    // Handle --add flag
    if let Some(ticker) = args.add {
        config.add_ticker(ticker.clone());
        config.save()?;
        println!("Added {} to watchlist", ticker);
        return Ok(());
    }
    
    // If a specific ticker is provided, show only that one
    if let Some(ticker) = args.ticker {
        fetch_and_display(&ticker).await?;
        return Ok(());
    }
    
    // Otherwise, show all saved tickers
    if config.tickers.is_empty() {
        println!("No tickers in watchlist. Add one with: stock-cli --add TICKER");
        return Ok(());
    }
    
    println!("Fetching data for {} ticker(s)...", config.tickers.len());
    
    for ticker in &config.tickers {
        match fetch_and_display(ticker).await {
            Ok(_) => {},
            Err(e) => eprintln!("Error fetching {}: {}", ticker, e),
        }
    }
    
    Ok(())
}