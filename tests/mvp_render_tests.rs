//! MVP render proof — the 7 diagram types that gate the native WebView removal:
//! flowchart/graph, sequenceDiagram, classDiagram, stateDiagram-v2, erDiagram,
//! pie, gantt.
//!
//! Each type must (a) render via `render_strict` returning `Ok`, (b) produce an
//! `<svg>` root with at least one child element, and (c) satisfy the egress
//! invariant (no non-`data:` image href, no `<script>`, no inline event-handler
//! attributes). erDiagram is included specifically because it had no prior test
//! coverage in the fork.

use mermaid_rs_renderer::{RenderOptions, render_strict};

/// Child element tags the SVG renderer emits; presence of any proves the root
/// has rendered content (not an empty `<svg/>`).
const CHILD_TAGS: &[&str] = &[
    "<rect",
    "<path",
    "<text",
    "<circle",
    "<line",
    "<polygon",
    "<polyline",
    "<g ",
    "<g>",
    "<ellipse",
    "<tspan",
];

/// External-reference markers that would indicate network egress in the SVG.
const EXTERNAL_HREF_MARKERS: &[&str] = &[
    "href=\"http",
    "href='http",
    "href=\"//",
    "href='//",
    "xlink:href=\"http",
    "xlink:href='http",
    "url(http",
    "url('http",
    "url(\"http",
];

fn assert_has_svg_root_with_child(svg: &str, label: &str) {
    assert!(svg.contains("<svg"), "{label}: missing <svg> root");
    assert!(svg.contains("</svg>"), "{label}: missing </svg> close");
    let child_count = CHILD_TAGS.iter().filter(|t| svg.contains(**t)).count();
    assert!(
        child_count >= 1,
        "{label}: <svg> root has no recognized child elements"
    );
}

/// True if `svg` contains a whitespace-prefixed inline event handler such as
/// `onclick=`, `onload=`, `onerror=` (HTML/SVG event-handler attributes all
/// start with `on` followed by lowercase letters and `=`). Hand-written scan —
/// integration tests cannot reach the crate's regular (non-dev) dependencies,
/// so no regex.
fn contains_event_handler(svg: &str) -> bool {
    let bytes = svg.as_bytes();
    for i in 0..bytes.len() {
        let prev_is_ws_or_quote = i == 0
            || bytes[i - 1].is_ascii_whitespace()
            || bytes[i - 1] == b'"'
            || bytes[i - 1] == b'\'';
        if !prev_is_ws_or_quote {
            continue;
        }
        if bytes[i] != b'o' || bytes.get(i + 1) != Some(&b'n') {
            continue;
        }
        // require at least one lowercase letter then '=' (e.g. onclick=)
        let mut j = i + 2;
        let mut saw_alpha = false;
        while j < bytes.len() && bytes[j].is_ascii_lowercase() {
            saw_alpha = true;
            j += 1;
        }
        if saw_alpha && j < bytes.len() && bytes[j] == b'=' {
            return true;
        }
    }
    false
}

/// F1-AC5 egress invariant: no `<script>`, no external (non-`data:`) href/url,
/// no inline event handlers.
fn assert_egress_clean(svg: &str, label: &str) {
    let lower = svg.to_ascii_lowercase();
    assert!(!lower.contains("<script"), "{label}: SVG contains <script>");
    for marker in EXTERNAL_HREF_MARKERS {
        assert!(
            !lower.contains(marker),
            "{label}: SVG contains external reference '{marker}'"
        );
    }
    assert!(
        !contains_event_handler(&lower),
        "{label}: SVG contains an inline event-handler attribute"
    );
}

/// Render one MVP source and run every gate against it.
fn assert_mvp_renders(label: &str, source: &str) {
    let result = render_strict(source, RenderOptions::default());
    let svg = result.unwrap_or_else(|e| panic!("{label}: render_strict returned Err: {e:?}"));
    assert_has_svg_root_with_child(&svg, label);
    assert_egress_clean(&svg, label);
}

#[test]
fn test_flowchart_renders() {
    assert_mvp_renders(
        "flowchart",
        r#"flowchart LR
    A[Start] --> B{Decision}
    B -->|Yes| C[OK]
    B -->|No| D[Cancel]"#,
    );
}

#[test]
fn test_sequence_diagram_renders() {
    assert_mvp_renders(
        "sequenceDiagram",
        r#"sequenceDiagram
    Alice->>Bob: Hello Bob
    Bob-->>Alice: Hi Alice"#,
    );
}

#[test]
fn test_class_diagram_renders() {
    assert_mvp_renders(
        "classDiagram",
        r#"classDiagram
    Animal <|-- Dog
    Animal : +int age
    Dog : +bark()"#,
    );
}

#[test]
fn test_state_diagram_v2_renders() {
    assert_mvp_renders(
        "stateDiagram-v2",
        r#"stateDiagram-v2
    [*] --> Idle
    Idle --> Running : start
    Running --> [*]"#,
    );
}

#[test]
fn test_er_diagram_renders() {
    // erDiagram had no prior coverage in the fork — this establishes it.
    assert_mvp_renders(
        "erDiagram",
        r#"erDiagram
    CUSTOMER ||--o{ ORDER : places
    ORDER ||--|{ LINE_ITEM : contains"#,
    );
}

#[test]
fn test_pie_renders() {
    assert_mvp_renders(
        "pie",
        r#"pie title Pets
    "Dogs" : 50
    "Cats" : 30"#,
    );
}

#[test]
fn test_gantt_renders() {
    assert_mvp_renders(
        "gantt",
        r#"gantt
    title A Gantt Diagram
    dateFormat YYYY-MM-DD
    section Section
    Task 1 :a1, 2024-01-01, 30d
    Task 2 :after a1, 20d"#,
    );
}
