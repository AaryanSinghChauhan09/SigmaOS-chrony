// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use chrony::parse_chrony_conf;

#[test]
fn parse_chrony_conf_reads_pool_and_server_entries() {
    // Arrange
    let conf = "# comment\npool deb.debian.org iburst\nserver time.sigmaos.invalid iburst\n";

    // Act
    let servers = parse_chrony_conf(conf);

    // Assert
    assert_eq!(servers.len(), 2);
}
