#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-chrony: NTP client library.
//!
//! Real SNTP implementation (RFC 4330) in `sigmatime`: UDP/123
//! queries, clock-offset computation, server state, `date`-based
//! clock apply, `/etc/chrony.conf`-style sources. This crate root
//! re-exports the public API.

pub mod sigmatime;

use std::path::{Path, PathBuf};

pub use sigmatime::{
    sntp_query, NtpServer, SigmaTime, SntpReply, SyncStats, SyncStatus, TimeConfig, TimeSource,
};

/// Default chrony config path.
pub const CHRONY_CONF_PATH: &str = "/etc/chrony.conf";

/// Parse `server`/`pool` directives from a chrony.conf-style file
/// into NTP servers. Ignores comments (`#`), blank lines, and all
/// other directives. `pool` entries get port 123 like `server`.
pub fn parse_chrony_conf(text: &str) -> Vec<NtpServer> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with(';') {
            continue;
        }
        let mut it = t.split_whitespace();
        let directive = it.next().unwrap_or("");
        if directive != "server" && directive != "pool" {
            continue;
        }
        let Some(host) = it.next() else { continue };
        // Skip options like `iburst`, `prefer`, `minpoll`.
        let mut server = NtpServer::new(host.to_string());
        // chrony.conf supports `port N` option.
        let toks: Vec<&str> = it.collect();
        for w in toks.windows(2) {
            if w[0] == "port" {
                if let Ok(p) = w[1].parse::<u16>() {
                    server = server.with_port(p);
                }
            }
        }
        out.push(server);
    }
    out
}

/// Read and parse the chrony config (`SIGMAOS_CHRONY_CONF` override).
pub fn load_sources(path: Option<&Path>) -> Result<Vec<NtpServer>, std::io::Error> {
    let p: PathBuf = path
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os("SIGMAOS_CHRONY_CONF").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(CHRONY_CONF_PATH));
    let text = std::fs::read_to_string(&p)?;
    Ok(parse_chrony_conf(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_chrony_conf() {
        let conf = "\
# chrony.conf\n\
driftfile /var/lib/chrony/drift\n\
server ntp.example.com iburst prefer\n\
pool pool.ntp.org iburst minpoll 4\n\
server 10.0.0.1 port 12345\n\
makestep 1.0 3\n\
rtcsync\n";
        let srcs = parse_chrony_conf(conf);
        assert_eq!(srcs.len(), 3);
        assert_eq!(srcs[0].address, "ntp.example.com");
        assert_eq!(srcs[0].port, 123);
        assert_eq!(srcs[1].address, "pool.ntp.org");
        assert_eq!(srcs[2].port, 12345);
    }
}
