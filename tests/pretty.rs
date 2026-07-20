//! End-to-end tests: parse JSON, lower to a `Doc`, render at a given width.

use expect_test::expect;
use strictly_pretty::doc::Doc;
use strictly_pretty::json;

/// Parse `input` and render it at `width`.
fn pp(input: &str, width: usize) -> String {
    let value: serde_json::Value = serde_json::from_str(input).unwrap();
    json::to_doc(&value).pretty(width)
}

#[test]
fn scalars_render_verbatim() {
    expect![[r#"null"#]].assert_eq(&pp("null", 80));
    expect![[r#"true"#]].assert_eq(&pp("true", 80));
    expect![[r#"42"#]].assert_eq(&pp("42", 80));
    expect![[r#""hi""#]].assert_eq(&pp(r#""hi""#, 80));
}

#[test]
fn empty_containers_stay_compact() {
    expect![[r#"[]"#]].assert_eq(&pp("[]", 80));
    expect![[r#"{}"#]].assert_eq(&pp("{}", 80));
}

#[test]
fn small_structures_fit_on_one_line() {
    expect![[r#"[ 1, 2, 3 ]"#]].assert_eq(&pp(r#"[1,2,3]"#, 80));
    expect![[r#"{ "a": 1, "b": 2 }"#]].assert_eq(&pp(r#"{"a":1,"b":2}"#, 80));
}

#[test]
fn wide_structures_break_across_lines() {
    expect![[r#"
        [
          "alpha",
          "beta",
          "gamma",
          "delta"
        ]"#]]
    .assert_eq(&pp(r#"["alpha","beta","gamma","delta"]"#, 20));
}

#[test]
fn nested_structures_break_only_where_needed() {
    // The outer object doesn't fit, but the inner array does — so the array
    // stays flat while the object breaks.
    expect![[r#"
        {
          "name": "widget",
          "tags": [ 1, 2, 3 ]
        }"#]]
    .assert_eq(&pp(r#"{"name":"widget","tags":[1,2,3]}"#, 24));
}

#[test]
fn width_controls_layout() {
    let input = r#"{"a":1,"b":2}"#;
    // Fits at 80.
    expect![[r#"{ "a": 1, "b": 2 }"#]].assert_eq(&pp(input, 80));
    // Too narrow: breaks.
    expect![[r#"
        {
          "a": 1,
          "b": 2
        }"#]]
    .assert_eq(&pp(input, 10));
}

#[test]
fn strings_are_escaped() {
    expect![[r#""a\"b""#]].assert_eq(&pp(r#""a\"b""#, 80));
    expect![[r#"{ "key\n": "val\t" }"#]].assert_eq(&pp(r#"{"key\n":"val\t"}"#, 80));
}

#[test]
fn doc_combinators_compose_directly() {
    // The core is usable without going through the JSON frontend.
    let doc = Doc::text("f(") + (Doc::softline() + Doc::text("x")).nest(2) + Doc::softline() + Doc::text(")");
    let grouped = doc.group();
    expect![[r#"f(x)"#]].assert_eq(&grouped.pretty(80));
    expect![[r#"
        f(
          x
        )"#]]
    .assert_eq(&grouped.pretty(2));
}
