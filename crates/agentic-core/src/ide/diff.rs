use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DiffHunkLine {
    pub kind: String,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiffSummary {
    pub added: usize,
    pub removed: usize,
    pub unchanged: usize,
    pub lines: Vec<DiffHunkLine>,
}

pub fn compute_line_diff(original: &str, proposed: &str) -> DiffSummary {
    let a: Vec<&str> = original.lines().collect();
    let b: Vec<&str> = proposed.lines().collect();
    if a.len() * b.len() > 250_000 {
        return fast_fallback_diff(&a, &b);
    }
    let m = a.len();
    let n = b.len();
    let mut dp = vec![vec![0u32; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut lines = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    let (mut added, mut removed, mut unchanged) = (0usize, 0usize, 0usize);
    while i < m && j < n {
        if a[i] == b[j] {
            unchanged += 1;
            lines.push(DiffHunkLine {
                kind: "ctx".into(),
                old_line: Some(i + 1),
                new_line: Some(j + 1),
                text: a[i].to_string(),
            });
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            removed += 1;
            lines.push(DiffHunkLine {
                kind: "del".into(),
                old_line: Some(i + 1),
                new_line: None,
                text: a[i].to_string(),
            });
            i += 1;
        } else {
            added += 1;
            lines.push(DiffHunkLine {
                kind: "add".into(),
                old_line: None,
                new_line: Some(j + 1),
                text: b[j].to_string(),
            });
            j += 1;
        }
    }
    while i < m {
        removed += 1;
        lines.push(DiffHunkLine {
            kind: "del".into(),
            old_line: Some(i + 1),
            new_line: None,
            text: a[i].to_string(),
        });
        i += 1;
    }
    while j < n {
        added += 1;
        lines.push(DiffHunkLine {
            kind: "add".into(),
            old_line: None,
            new_line: Some(j + 1),
            text: b[j].to_string(),
        });
        j += 1;
    }
    DiffSummary { added, removed, unchanged, lines }
}

fn fast_fallback_diff(a: &[&str], b: &[&str]) -> DiffSummary {
    let mut lines = Vec::new();
    let max = a.len().max(b.len());
    let (mut added, mut removed, mut unchanged) = (0, 0, 0);
    for idx in 0..max {
        match (a.get(idx), b.get(idx)) {
            (Some(x), Some(y)) if x == y => {
                unchanged += 1;
                lines.push(DiffHunkLine {
                    kind: "ctx".into(),
                    old_line: Some(idx + 1),
                    new_line: Some(idx + 1),
                    text: (*x).to_string(),
                });
            }
            (Some(x), Some(y)) => {
                removed += 1;
                added += 1;
                lines.push(DiffHunkLine { kind: "del".into(), old_line: Some(idx + 1), new_line: None, text: (*x).to_string() });
                lines.push(DiffHunkLine { kind: "add".into(), old_line: None, new_line: Some(idx + 1), text: (*y).to_string() });
            }
            (Some(x), None) => {
                removed += 1;
                lines.push(DiffHunkLine { kind: "del".into(), old_line: Some(idx + 1), new_line: None, text: (*x).to_string() });
            }
            (None, Some(y)) => {
                added += 1;
                lines.push(DiffHunkLine { kind: "add".into(), old_line: None, new_line: Some(idx + 1), text: (*y).to_string() });
            }
            (None, None) => {}
        }
    }
    DiffSummary { added, removed, unchanged, lines }
}
