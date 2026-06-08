<p align="center"><img src="logo.svg" width="96" height="96" alt="foundry-textdiff"></p>

<h1 align="center">foundry-textdiff</h1>

<p align="center">From-scratch line <b>diff (LCS)</b> + <b>Levenshtein</b> edit distance in pure, zero-dependency Rust — also compiles to WebAssembly.</p>

<p align="center">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-blue">
  <img alt="Dependencies" src="https://img.shields.io/badge/dependencies-0-brightgreen">
  <img alt="Rust" src="https://img.shields.io/badge/rust-stable-orange">
  <img alt="WASM" src="https://img.shields.io/badge/wasm-ready-654ff0">
  <img alt="Tests" src="https://img.shields.io/badge/tests-passing-success">
</p>



---

Part of the **Foundry Tools** engines: behind the in-browser Diff Viewer and Spell Checker.
`#![forbid(unsafe_code)]`.

## Use it (Rust)
```rust
use foundry_textdiff::{diff_lines, diff_stats, levenshtein, Op};

assert_eq!(levenshtein("kitten", "sitting"), 3);

for op in diff_lines("a\nb\nc", "a\nx\nc") {
    match op { Op::Equal(s) => println!("  {s}"), Op::Add(s) => println!("+ {s}"), Op::Delete(s) => println!("- {s}") }
}
let (added, removed, unchanged) = diff_stats(&diff_lines("a\nb", "a\nb\nc"));
```

## Use it (WebAssembly)
```bash
wasm-pack build --target web --release
```
```js
import init, { lev, diff_unified } from "./pkg/foundry_textdiff.js";
await init();
lev("kitten", "sitting");           // 3
diff_unified(oldText, newText);     // "  a\n- b\n+ x\n  c"
```

## Test
```bash
cargo test   # Levenshtein vectors (kitten/sitting=3 …) + diff counts/order/insert/delete
```

## License
MIT © Ross Ward
