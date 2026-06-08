use std::{env, fs, path::PathBuf, process};

use crm_ge::{
    benchmarks,
    evolution::{run_all, run_one},
};
use serde::Serialize;

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        return Err(usage());
    };

    match command.as_str() {
        "evolve" => {
            let mut benchmark_id = None;
            let mut out = None;
            let mut seed = 1_u64;

            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--benchmark" => benchmark_id = args.next(),
                    "--out" => out = args.next(),
                    "--seed" => {
                        let value = args
                            .next()
                            .ok_or_else(|| "--seed requires a value".to_string())?;
                        seed = value
                            .parse()
                            .map_err(|_| format!("invalid seed value: {value}"))?;
                    }
                    _ => return Err(format!("unknown argument: {arg}\n{}", usage())),
                }
            }

            let benchmark_id = benchmark_id.ok_or_else(|| "--benchmark is required".to_string())?;
            let output_path = out.unwrap_or_else(|| format!("runs/{benchmark_id}.json"));

            if benchmark_id == "all-publication" {
                write_json(&output_path, &run_all(seed))?;
            } else {
                let benchmark = benchmarks::get(&benchmark_id).ok_or_else(|| {
                    format!(
                        "unknown benchmark '{benchmark_id}'. Available: {}",
                        benchmarks::ids().join(", ")
                    )
                })?;
                write_json(&output_path, &run_one(&benchmark, seed))?;
            }
            println!("wrote {output_path}");
            Ok(())
        }
        "score-oracles" => {
            for benchmark in benchmarks::all() {
                let machine = (benchmark.oracle)();
                let train = benchmark.score(&machine, benchmarks::Split::Train);
                let validation = benchmark.score(&machine, benchmarks::Split::Validation);
                println!(
                    "{} train {}/{} validation {}/{}",
                    benchmark.id,
                    train.passed_cases,
                    train.total_cases,
                    validation.passed_cases,
                    validation.total_cases
                );
            }
            Ok(())
        }
        _ => Err(usage()),
    }
}

fn write_json(path: &str, value: &impl Serialize) -> Result<(), String> {
    let path = PathBuf::from(path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("failed to create {}: {err}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(value)
        .map_err(|err| format!("failed to serialize output: {err}"))?;
    fs::write(&path, json).map_err(|err| format!("failed to write {}: {err}", path.display()))
}

fn usage() -> String {
    "usage:\n  crm-ge evolve --benchmark <id|all-publication> [--out runs/best.json] [--seed 1]\n  crm-ge score-oracles".to_string()
}
