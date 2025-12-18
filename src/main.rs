use clap::Parser;
use sawyer::cli::Args;
use sawyer::pipeline;

fn main() -> sawyer::error::Result<()> {
    let args = Args::parse();
    pipeline::run(args)
}
