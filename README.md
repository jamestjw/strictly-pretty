# strictly-pretty

A width-aware JSON pretty printer in Rust, built on Christian Lindig's
[*Strictly Pretty*](https://lindig.github.io/papers/strictly-pretty-2000.pdf) (2000) —
a strict reformulation of Wadler's *A prettier printer*.

A format-agnostic layout core (`Doc` + a worklist renderer) with pluggable
frontends. JSON is the first; arbitrary `serde` types are next.

## Use

```bash
# from a file or stdin; --width sets the target line width (default 80)
echo '{"name":"widget","tags":[1,2,3]}' | cargo run -q --bin sp -- --width 24
```

```
{
  "name": "widget",
  "tags": [ 1, 2, 3 ]
}
```

Each `group` lays out flat if it fits, and breaks otherwise — independently, so
the object above breaks while its array stays on one line.

## As a library

```rust
use strictly_pretty::json;

let v: serde_json::Value = serde_json::from_str(r#"{"a":1,"b":[1,2,3]}"#)?;
println!("{}", json::to_doc(&v).pretty(80));
```

## Layout

- `src/doc.rs` — the `Doc` algebra (`text`, `line`, `nest`, `group`, …)
- `src/render.rs` — the Strictly Pretty engine (`fits` / `format`)
- `src/json.rs` — the JSON frontend (`serde_json::Value` → `Doc`)
- `src/main.rs` — the `sp` CLI

```bash
cargo test
```
