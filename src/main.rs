//! CLI: run the simulated incident, print both ports, metrics, and kills.

use missing_heartbeat::event::to_jsonl;
use missing_heartbeat::incident::{run_incident, SEED};
use missing_heartbeat::kill::evaluate;
use missing_heartbeat::ports::{structured_port, text_room};
use missing_heartbeat::replay::replay_jsonl;
use std::env;
use std::fs;
use std::process;

fn main() {
    let mut args = env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "run".to_string());
    match cmd.as_str() {
        "run" => {
            let mut seed = SEED;
            let mut out = None;
            while let Some(a) = args.next() {
                if a == "--seed" {
                    seed = args.next().and_then(|s| s.parse().ok()).unwrap_or(SEED);
                } else if a == "--out" {
                    out = args.next();
                }
            }
            let run = run_incident(seed);
            let jsonl = to_jsonl(&run.events);
            if let Some(path) = out {
                if let Err(e) = fs::write(&path, &jsonl) {
                    eprintln!("write failed: {e}");
                    process::exit(1);
                }
            }
            print!("{}", text_room(&run));
            println!("structured: {}", structured_port(&run.views));
            print!("{}", run.metrics.report());
            for k in evaluate() {
                println!("kill {} {} {}", k.id, k.status, k.detail);
            }
        }
        "replay" => {
            let path = args.next().unwrap_or_else(|| {
                eprintln!("usage: missing-heartbeat replay <events.jsonl>");
                process::exit(2);
            });
            let text = fs::read_to_string(&path).unwrap_or_else(|e| {
                eprintln!("read failed: {e}");
                process::exit(1);
            });
            match replay_jsonl(&text) {
                Ok(sum) => {
                    println!(
                        "replay events={}/{} steps={}/12 resolution={}",
                        sum.events,
                        sum.events,
                        sum.steps.len(),
                        sum.resolution.unwrap_or_else(|| "none".to_string())
                    );
                    for (i, kind) in sum.steps.iter().enumerate() {
                        println!("step {}/12 {}", i + 1, kind);
                    }
                }
                Err(e) => {
                    eprintln!("replay failed: {e}");
                    process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("usage: missing-heartbeat [run|replay]");
            process::exit(2);
        }
    }
}
