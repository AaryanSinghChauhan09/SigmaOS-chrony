#![forbid(unsafe_code)]
//! SigmaOS-chrony — NTP client CLI.
//!
//! Commands:
//!   sources [FILE]           List NTP sources from chrony.conf
//!   query HOST [PORT]        One-shot SNTP query (offset/delay/stratum)
//!   sync HOST [PORT]         Query and apply offset via `date`
//!   status                   Local clock sync status
//!
//! Env: SIGMAOS_CHRONY_CONF (default /etc/chrony.conf).

use std::process::ExitCode;

use chrony::{load_sources, sntp_query};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-chrony: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-chrony <command>\n\
         \n\
         commands:\n\
         \x20 sources [FILE]\n\
         \x20 query HOST [PORT]\n\
         \x20 sync HOST [PORT]\n\
         \x20 status";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        help();
    }
    match args[0].as_str() {
        "sources" => {
            let path = args.get(1).map(std::path::Path::new);
            match load_sources(path) {
                Ok(srcs) => {
                    for s in srcs {
                        println!("{}:{}", s.address, s.port);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format_args!("cannot read chrony.conf: {e}")),
            }
        }
        "query" => {
            let Some(host) = args.get(1) else { usage() };
            let port: u16 = args.get(2).and_then(|p| p.parse().ok()).unwrap_or(123);
            match sntp_query(host, port) {
                Ok(r) => {
                    println!("offset: {} ms", r.offset_ms);
                    println!("delay:  {} ms", r.delay_ms);
                    println!("stratum: {}", r.stratum);
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "sync" => {
            let Some(host) = args.get(1) else { usage() };
            let port: u16 = args.get(2).and_then(|p| p.parse().ok()).unwrap_or(123);
            match sntp_query(host, port) {
                Ok(r) => {
                    println!("offset {} ms vs {}", r.offset_ms, host);
                    // Apply offset: adjust system clock by offset ms.
                    // date -s "@<epoch>" sets absolute time.
                    let target = (now_unix() as i64 + r.offset_ms / 1000).max(0) as u64;
                    let out = std::process::Command::new("date")
                        .args(["-s", &format!("@{target}")])
                        .output();
                    match out {
                        Ok(o) if o.status.success() => {
                            println!("clock stepped to @{}", target);
                            ExitCode::SUCCESS
                        }
                        Ok(o) => fail(format_args!(
                            "date -s failed: {}",
                            String::from_utf8_lossy(&o.stderr).trim()
                        )),
                        Err(e) => fail(format_args!("cannot run date: {e}")),
                    }
                }
                Err(e) => fail(e),
            }
        }
        "status" => {
            // Report whether the clock looks synced: compare `date`
            // against a quick SNTP query to the first configured source.
            let srcs = load_sources(None).unwrap_or_default();
            if srcs.is_empty() {
                println!("no NTP sources configured");
                return ExitCode::from(1);
            }
            let s = &srcs[0];
            match sntp_query(&s.address, s.port) {
                Ok(r) => {
                    println!("source: {}:{}", s.address, s.port);
                    println!("offset: {} ms", r.offset_ms);
                    println!("stratum: {}", r.stratum);
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format_args!("{}: {e}", s.address)),
            }
        }
        _ => usage(),
    }
}
