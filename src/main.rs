use clap::Parser;
use tokio::{net::TcpStream, time::timeout};
use std::time::Duration;
use futures::stream::{FuturesUnordered, StreamExt};

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args{
    target: String,

    #[arg(short, long, default_value_t = 1)]
    start: u16,

    #[arg(short, long, default_value_t = 1024)]
    end: u16,

    #[arg(short, long, default_value_t = 500)]
    timeout: u64,

    #[arg(short, long, default_value_t = 100)]
    limit: usize,
}

#[tokio::main]
async fn main(){
    let args = Args::parse();

    let raw_target = args.target.clone();
    
    let target = match  tokio::net::lookup_host((raw_target.as_str(), 0)).await {
        Ok(mut iter) => iter.next().map(|sock| sock.ip().to_string()).unwrap_or(args.target),
        Err(_) => {
            eprintln!("Failed to resolve host: {}", args.target);
            return;
        }
    };

    println!("Scanning {} ports {}-{} with timeout={}ms, limit={}...", target, args.start, args.end, args.timeout, args.limit);

    let mut futures = FuturesUnordered::new();
    let mut active = 0;

    for port in args.start..=args.end{
        let addr = format!("{}:{}", target, port);
        let timeout_ms = Duration::from_millis(args.timeout);

        while active >= args.limit{
            if let Some(_) = futures.next().await{
                active -= 1;
            }
        }

        let fut = async move {
            match timeout(timeout_ms, TcpStream::connect(&addr)).await {
                Ok(Ok(_stream)) => {
                    println!("Port {:<5} is OPEN", port);
                }
                _ => {}
            }
        };

        futures.push(fut);
        active += 1;
    }

    while futures.next().await.is_some(){}
    println!("\n Scan complete");
}