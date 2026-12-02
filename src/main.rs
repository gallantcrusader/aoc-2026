use clap::Parser;
mod challenges;
use challenges::*;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    #[arg(short, long)]
    pub challenge: String,
}

const CHALLENGES: &[&str] = &["day1", "day2"];

fn main() {
    let cli = Cli::parse();

    match cli.challenge.as_str() {
        "day1" => day1::run(),
        "day2" => day2::run(),
        _ => println!("Current challenges: {:?}", CHALLENGES),
    }
}
