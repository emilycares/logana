use clap::Parser;
use logana::{core::config::Args, run};

#[tokio::main(worker_threads = 2)]
async fn main() {
    let args = Args::parse();

    if let Ok(dir) = std::env::current_dir()
        && let Some(dir) = dir.to_str()
    {
        run(args, dir).await;
    }
}
