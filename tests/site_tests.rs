// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Verifies the public site-building behavior.

use std::fs;

use qubit_infra_pages::build;
use tempfile::tempdir;

#[test]
fn test_builds_default_bilingual_site() {
    let project = tempdir().expect("temporary project directory should be created");
    fs::write(project.path().join("README.md"), "# Hello\n\nRust project.").expect("English README should be written");
    fs::write(project.path().join("README.zh_CN.md"), "# 你好\n\nRust 项目。")
        .expect("Chinese README should be written");

    let output = project.path().join("public");
    build(project.path(), &output).expect("default site should be built");

    assert!(output.join("index.html").is_file());
    assert!(output.join("zh_CN/index.html").is_file());
}

#[test]
fn test_builds_configured_assets_and_optional_reports() {
    let project = tempdir().expect("temporary project directory should be created");
    fs::create_dir_all(project.path().join(".infra/pages")).expect("pages configuration directory should be created");
    fs::write(project.path().join("README.md"), "# Hello").expect("README should be written");
    fs::create_dir(project.path().join("assets")).expect("asset directory should be created");
    fs::write(project.path().join("assets/site.css"), "body {}").expect("asset should be written");
    fs::write(project.path().join("ci-summary.json"), "{}\n").expect("metadata should be written");
    fs::write(
        project.path().join(".infra/pages/pages.json"),
        concat!(
            r#"{"languages":{"en":{"readme":"README.md","output":"index.html","label":"English"}},"#,
            r#""assets":["assets"],"metadata":{"source":"ci-summary.json","output":"ci-summary.json"}}"#,
        ),
    )
    .expect("configuration should be written");

    let output = project.path().join("public");
    build(project.path(), &output).expect("configured site should be built");

    assert!(output.join("assets/site.css").is_file());
    assert_eq!(
        fs::read_to_string(output.join("ci-summary.json")).expect("copied metadata should be readable"),
        "{}\n"
    );
}

#[test]
fn test_renders_readme_markdown_and_complete_relative_navigation() {
    let project = tempdir().unwrap();
    let readme = "# Hello\n\n[![CI](https://example.com/badge.svg)](https://example.com)\n\n### Usage\n\n**bold** and `code`.\n\n```rust\nfn main() {\n    println!(\"<hello>\");\n}\n```\n\n| A | B |\n| --- | --- |\n| one | two |\n\n- first\n- second\n";
    fs::write(project.path().join("README.md"), readme).unwrap();
    fs::write(project.path().join("README.zh_CN.md"), readme).unwrap();
    let output = project.path().join("public");
    build(project.path(), &output).unwrap();
    let english = fs::read_to_string(output.join("index.html")).unwrap();
    let chinese = fs::read_to_string(output.join("zh_CN/index.html")).unwrap();
    for fragment in [
        "<h3",
        "<table>",
        "<ul>",
        "<strong>bold</strong>",
        "<code>code</code>",
        "<pre><code class=\"language-rust\">",
        "    println!",
        "<img src=",
        "href=\"zh_CN/index.html\"",
        "name=\"viewport\"",
    ] {
        assert!(english.contains(fragment), "missing {fragment}: {english}");
    }
    assert!(chinese.contains("href=\"../index.html\""));
    assert!(chinese.contains("href=\"../zh_CN/index.html\""));
}
