use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Args {
    /// Increase verbosity
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    verbose: u8,

    /// Problem to run
    #[command(subcommand)]
    problem: Problem,
}

#[derive(Subcommand)]
enum Problem {
    Day1 {
        #[arg(long)]
        test: bool,
    },
    Day2 {
        #[arg(long)]
        test: bool,
    },
}

impl Problem {
    fn run(&self) -> Result<(), String> {
        match self {
            Self::Day1 { test } => { advent2026::day1::run(*test) },
            Self::Day2 { test } => { advent2026::day2::run(*test) },
        }
    }
}

fn main() -> Result<(), String> {
    let cli = Args::parse();
    advent2026::set_verbosity(cli.verbose);
    cli.problem.run()
}