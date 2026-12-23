use std::thread;
use std::time::Duration;

use clap::Parser;

#[derive(Parser)]
#[command(name = "rust-boykisser-timer")]
struct Args {
    #[arg(short, long, default_value_t = 25)]
    focus: u64,
    #[arg(short, long, default_value_t = 5)]
    rest: u64,
    #[arg(short, long, default_value_t = 1)]
    rounds: u32,
}

fn countdown(label: &str, minutes: u64) {
    println!("{label}");
    for remaining in (1..=minutes * 60).rev() {
        let minutes = remaining / 60;
        let seconds = remaining % 60;
        print!("\rBoykisser: {:02}:{:02}", minutes, seconds);
        thread::sleep(Duration::from_secs(1));
    }
    println!("\nDone.");
}

fn main() {
    let args = Args::parse();
    println!("Boykisser Focus Timer");
    for round in 1..=args.rounds {
        countdown(
            &format!("Round {round}/{} - focus", args.rounds),
            args.focus,
        );
        if round < args.rounds {
            countdown("Rest", args.rest);
        }
    }
}
