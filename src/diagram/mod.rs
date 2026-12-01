//! Native SVG diagram renderer.
//!
//! Six diagram families are supported:
//!
//! - [`flowchart`] — `flowchart TD|LR|RL|BT` / `graph …` with all the
//!   standard node shapes and edge operators.
//! - [`pie`] — `pie title …` with `label : value` rows.
//! - [`gantt`] — `gantt` with `dateFormat`, `section`, task bars and
//!   `after` dependencies.
//! - [`class`] — `classDiagram` with class headers, fields, methods,
//!   and UML relationship arrows.
//! - [`dot`] — Graphviz `digraph`/`graph` syntax with `->`/`--` edges
//!   and quoted/identifier nodes.
//! - [`plantuml`] — PlantUML `@startuml` class diagrams with bodies,
//!   stereotypes, cardinalities and relation labels.
//!
//! All renderers share the [`common`] helpers (text measurement,
//! shape paths, palette, escape). The public entry point is
//! [`render`] — it dispatches to the right submodule based on the
//! first non-blank line of the source. Returns `None` when no
//! renderer recognises the source so the caller can fall back to a
//! fenced code block.

pub mod class;
pub mod common;
pub mod dot;
pub mod flowchart;
pub mod gantt;
pub mod pie;
pub mod plantuml;

/// Dispatch a diagram source string to the right renderer. Returns
/// `None` when nothing recognised the syntax.
pub fn render(src: &str) -> Option<String> {
    match kind_of(src)? {
        "flowchart" => flowchart::render(src),
        "pie" => pie::render(src),
        "gantt" => gantt::render(src),
        "class" => class::render(src),
        "plantuml" => plantuml::render(src),
        "dot" => dot::render(src),
        _ => None,
    }
}

/// Which renderer family `render` would dispatch to for `src`. Lets
/// `markdown.rs` pick the right fenced-code-block class without
/// running the full pipeline twice.
pub fn kind_of(src: &str) -> Option<&'static str> {
    let mut source = src.trim_start();
    while source.starts_with("%%") {
        source = source.split_once('\n')?.1.trim_start();
    }
    let keyword_end = source
        .find(|c: char| c.is_whitespace() || c == '{')
        .unwrap_or(source.len());
    let first = source[..keyword_end].to_ascii_lowercase();
    let header = source[keyword_end..].trim_start();
    match first.as_str() {
        "graph" => {
            // Both languages accept a graph named LR. The DOT header ends in a brace.
            let after_name = header
                .trim_start_matches(|c: char| !c.is_whitespace() && c != '{')
                .trim_start();
            if header.starts_with('{') || after_name.starts_with('{') || header.starts_with('"') {
                Some("dot")
            } else {
                Some("flowchart")
            }
        }
        "strict"
            if header
                .split([' ', '{', '\n', '\t', '\r'])
                .next()
                .is_some_and(|w| {
                    w.eq_ignore_ascii_case("graph") || w.eq_ignore_ascii_case("digraph")
                }) =>
        {
            Some("dot")
        }
        "flowchart" => Some("flowchart"),
        "pie" => Some("pie"),
        "gantt" => Some("gantt"),
        "classdiagram" => Some("class"),
        "@startuml" => Some("plantuml"),
        "digraph" | "strictdigraph" | "strictgraph" => Some("dot"),
        _ => None,
    }
}
