// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Converts the supported README subset into standalone HTML.

/// Converts CommonMark and GitHub tables, strikethrough, and task lists to
/// HTML.
///
/// The `title` argument is retained for the renderer interface but is not
/// emitted by this conversion step. Markdown structure and escaping are handled
/// by the CommonMark parser.
///
/// # Parameters
///
/// * `markdown` - Markdown text containing headings, paragraphs, and supported
///   inline markers.
/// * `title` - Renderer title retained for the interface but not emitted.
///
/// # Returns
///
/// Returns the converted HTML fragment without a document wrapper.
#[must_use]
pub(crate) fn markdown_to_html(markdown: &str, title: &str) -> String {
    let options = pulldown_cmark::Options::ENABLE_TABLES
        | pulldown_cmark::Options::ENABLE_STRIKETHROUGH
        | pulldown_cmark::Options::ENABLE_TASKLISTS;
    let parser = pulldown_cmark::Parser::new_ext(markdown, options);
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, parser);
    let _ = title;
    html
}

/// Escapes text characters that have HTML significance.
///
/// # Parameters
///
/// * `value` - Text to escape.
///
/// # Returns
///
/// Returns text with ampersands and angle brackets replaced by HTML entities.
#[must_use]
pub(crate) fn html_text(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Escapes text for safe use inside an HTML attribute.
///
/// # Parameters
///
/// * `value` - Attribute text to escape.
///
/// # Returns
///
/// Returns text escaped for HTML text and double-quoted attribute contexts.
#[must_use]
pub(crate) fn html_attr(value: &str) -> String {
    html_text(value).replace('"', "&quot;")
}

/// Wraps rendered content in the standalone site page template.
///
/// # Parameters
///
/// * `title` - Document title inserted into the escaped `<title>` element.
/// * `body` - Rendered HTML fragment inserted into the document body.
/// * `links` - Already-rendered navigation links inserted into the document
///   nav.
///
/// # Returns
///
/// Returns a complete standalone HTML document.
#[must_use]
pub(crate) fn page(title: &str, body: &str, links: &str) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title><style>{}</style></head><body><nav>{}</nav>{}</body></html>\n",
        html_text(title),
        include_str!("site.css"),
        links,
        body
    )
}
