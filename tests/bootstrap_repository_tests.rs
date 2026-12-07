// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

const TOOLS_REPOSITORY_HTTPS: &str = "https://github.com/qubit-ltd/rs-infra-tools.git";
const TOOLS_REPOSITORY_SSH: &str = "git@github.com:qubit-ltd/rs-infra-tools.git";
const TOOLS_REPOSITORY_SSH_URL: &str = "ssh://git@github.com/qubit-ltd/rs-infra-tools.git";

#[test]
fn test_remote_ci_bootstrap_supports_https_and_ssh_for_public_tools_repository() {
    let updater = include_str!("../update-infra.sh");
    let bootstrap = include_str!("../.infra/bootstrap.sh");
    let snapshot = include_str!("../.infra/bootstrap-source.json");

    let repository_default = format!("${{RS_INFRA_TOOLS_REPOSITORY:-{TOOLS_REPOSITORY_HTTPS}}}");
    assert!(
        updater
            .lines()
            .any(|line| line == format!("repository={repository_default}")),
        "update-infra.sh must default to the public HTTPS tools repository"
    );
    assert!(
        bootstrap
            .lines()
            .any(|line| line == format!("manager_repo={repository_default}")),
        "bootstrap.sh must default to the public HTTPS tools repository"
    );
    assert!(
        snapshot.contains(&format!("\"source_repository\": \"{TOOLS_REPOSITORY_HTTPS}\"")),
        "bootstrap source snapshot must record the public HTTPS tools repository"
    );
    assert!(updater.contains(TOOLS_REPOSITORY_HTTPS));
    assert!(updater.contains(TOOLS_REPOSITORY_SSH));
    assert!(updater.contains(TOOLS_REPOSITORY_SSH_URL));
    assert!(
        bootstrap.contains("git@github.com:*)"),
        "bootstrap.sh must accept SCP-style SSH repository URLs"
    );
    assert!(
        bootstrap.contains("ssh://git@github.com/*)"),
        "bootstrap.sh must accept ssh:// repository URLs"
    );
    assert!(
        !snapshot.contains("git@github.com:"),
        "bootstrap source snapshot must not record an SSH repository URL"
    );
}
