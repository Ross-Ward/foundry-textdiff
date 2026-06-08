//! # foundry-textdiff
//!
//! From-scratch text algorithms in pure, zero-dependency Rust that also compile to WebAssembly:
//! a **line diff** via longest-common-subsequence (LCS) and **Levenshtein** edit distance. Part of
//! the Foundry Tools engines — behind the in-browser Diff Viewer and Spell Checker.
//!
//! ```
//! assert_eq!(foundry_textdiff::levenshtein("kitten", "sitting"), 3);
//! ```

#![forbid(unsafe_code)]

/// One line-diff operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Equal(String),
    Delete(String),
    Add(String),
}

/// Line-based diff of `a` and `b` using an LCS dynamic-programming table + backtrack.
pub fn diff_lines(a: &str, b: &str) -> Vec<Op> {
    let av: Vec<&str> = a.split('\n').collect();
    let bv: Vec<&str> = b.split('\n').collect();
    let (n, m) = (av.len(), bv.len());
    // dp[i][j] = LCS length of av[i..] and bv[j..]
    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if av[i] == bv[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut ops = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < n && j < m {
        if av[i] == bv[j] {
            ops.push(Op::Equal(av[i].to_string()));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            ops.push(Op::Delete(av[i].to_string()));
            i += 1;
        } else {
            ops.push(Op::Add(bv[j].to_string()));
            j += 1;
        }
    }
    while i < n { ops.push(Op::Delete(av[i].to_string())); i += 1; }
    while j < m { ops.push(Op::Add(bv[j].to_string())); j += 1; }
    ops
}

/// (added, removed, unchanged) line counts for a diff.
pub fn diff_stats(ops: &[Op]) -> (usize, usize, usize) {
    let mut add = 0;
    let mut del = 0;
    let mut eq = 0;
    for o in ops {
        match o {
            Op::Add(_) => add += 1,
            Op::Delete(_) => del += 1,
            Op::Equal(_) => eq += 1,
        }
    }
    (add, del, eq)
}

/// Levenshtein edit distance between two strings (Unicode scalar values).
pub fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (m, n) = (a.len(), b.len());
    if m == 0 { return n; }
    if n == 0 { return m; }
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut cur = vec![0usize; n + 1];
    for i in 1..=m {
        cur[0] = i;
        for j in 1..=n {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[n]
}

/// WebAssembly bindings (only built for wasm32).
#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::{diff_lines, levenshtein, Op};
    use wasm_bindgen::prelude::*;

    /// Levenshtein edit distance.
    #[wasm_bindgen]
    pub fn lev(a: &str, b: &str) -> usize {
        levenshtein(a, b)
    }

    /// Unified-style diff: each line prefixed with "  " / "+ " / "- ".
    #[wasm_bindgen]
    pub fn diff_unified(a: &str, b: &str) -> String {
        diff_lines(a, b)
            .into_iter()
            .map(|op| match op {
                Op::Equal(s) => format!("  {}", s),
                Op::Add(s) => format!("+ {}", s),
                Op::Delete(s) => format!("- {}", s),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levenshtein_vectors() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("flaw", "lawn"), 2);
        assert_eq!(levenshtein("", "abc"), 3);
        assert_eq!(levenshtein("abc", ""), 3);
        assert_eq!(levenshtein("same", "same"), 0);
        assert_eq!(levenshtein("sunday", "saturday"), 3);
    }

    #[test]
    fn diff_counts_and_order() {
        let ops = diff_lines("a\nb\nc", "a\nx\nc");
        let (add, del, eq) = diff_stats(&ops);
        assert_eq!((add, del, eq), (1, 1, 2));
        // unchanged lines preserved in order
        let equals: Vec<&String> = ops.iter().filter_map(|o| if let Op::Equal(s) = o { Some(s) } else { None }).collect();
        assert_eq!(equals, vec!["a", "c"]);
    }

    #[test]
    fn diff_pure_insert_and_delete() {
        let (a1, d1, e1) = diff_stats(&diff_lines("a\nb", "a\nb\nc"));
        assert_eq!((a1, d1, e1), (1, 0, 2)); // one line added
        let (a2, d2, e2) = diff_stats(&diff_lines("a\nb\nc", "a\nc"));
        assert_eq!((a2, d2, e2), (0, 1, 2)); // one line deleted
        let same = diff_lines("x\ny", "x\ny");
        assert_eq!(diff_stats(&same), (0, 0, 2));
    }
}
