// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Defines supported Pages command-line operations.

use clap::Subcommand;

/// Lists the operations supported by the command-line interface.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Renders configured README files into the output directory.
    Build,
    /// Creates a compressed pages artifact.
    Artifact,
    /// Creates a compressed artifact for deployment by GitHub Pages Actions.
    Deploy,
    /// Creates the default GitHub Pages artifact in the project directory.
    PublishGithubPages,
}
