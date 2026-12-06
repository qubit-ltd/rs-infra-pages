// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::path::PathBuf;

use clap::Parser;

use crate::command::Command;

/// Defines the command-line options for the pages tool.
#[derive(Debug, Parser)]
#[command(name = "rs-infra-pages")]
pub(super) struct Cli {
    /// Selects the project directory to process.
    #[arg(long, default_value = ".")]
    pub(super) project: PathBuf,
    /// Selects the directory where generated pages are written.
    #[arg(long, default_value = "public")]
    pub(super) output: PathBuf,
    /// Selects the artifact path used by artifact and deploy commands.
    #[arg(long, default_value = "pages-artifact.tar.gz")]
    pub(super) artifact: PathBuf,
    /// Selects the operation to perform.
    #[command(subcommand)]
    pub(super) command: Command,
}
