use cargo_metadata::Package;
use std::fs;
use std::path::Path;

use crate::report::CheckResult;

/// Recursively scan a package's `src/` directory for `unsafe` usage.
pub fn scan_for_unsafe(pkg: &Package) -> CheckResult {
    let Some(pkg_dir) = pkg.manifest_path.parent() else {
        return CheckResult::warn(
            format!("Unsafe scan ({})", pkg.name),
            "could not resolve package directory",
        );
    };

    let src_dir = pkg_dir.join("src");
    if !src_dir.exists() {
        return CheckResult::pass(
            format!("Unsafe scan ({})", pkg.name),
            "no src directory",
        );
    }

    let mut findings = Vec::new();
    collect_unsafe_in_dir(src_dir.as_std_path(), src_dir.as_std_path(), &mut findings);

    if findings.is_empty() {
        CheckResult::pass(
            format!("Unsafe scan ({})", pkg.name),
            "no unsafe blocks or items found",
        )
    } else {
        let count = findings.len();
        CheckResult::warn(
            format!("Unsafe scan ({})", pkg.name),
            format!("found {} occurrence(s)", count),
        )
        .with_details(findings)
        .with_hint("verify safety invariants and document with // SAFETY: comments")
    }
}

fn collect_unsafe_in_dir(root: &Path, dir: &Path, findings: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_unsafe_in_dir(root, &path, findings);
            continue;
        }

        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }

        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };

        let rel = path.strip_prefix(root).unwrap_or(&path);
        for line_num in find_unsafe_lines(&content) {
            findings.push(format!("{}:{}", rel.display(), line_num));
        }
    }
}

fn find_unsafe_lines(content: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    let mut in_block_comment = false;
    let mut in_raw_string: Option<usize> = None;

    for (idx, raw_line) in content.lines().enumerate() {
        let cleaned = strip_comments_and_strings(raw_line, &mut in_block_comment, &mut in_raw_string);
        if contains_unsafe_keyword(&cleaned) {
            lines.push(idx + 1);
        }
    }

    lines
}

fn contains_unsafe_keyword(line: &str) -> bool {
    let bytes = line.as_bytes();
    let needle = b"unsafe";
    let mut i = 0;

    while i + needle.len() <= bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            let before_ok = i == 0 || !is_ident_char(bytes[i - 1]);
            let after_idx = i + needle.len();
            let after_ok = after_idx == bytes.len() || !is_ident_char(bytes[after_idx]);
            if before_ok && after_ok {
                return true;
            }
        }
        i += 1;
    }

    false
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn is_ident_char_ch(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn strip_comments_and_strings(
    line: &str,
    in_block_comment: &mut bool,
    in_raw_string: &mut Option<usize>,
) -> String {
    let mut out = String::with_capacity(line.len());
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if let Some(hashes) = *in_raw_string {
            if chars[i] == '"' {
                let mut end_hashes = 0;
                let mut k = i + 1;
                while end_hashes < hashes && k < chars.len() && chars[k] == '#' {
                    end_hashes += 1;
                    k += 1;
                }
                if end_hashes == hashes {
                    *in_raw_string = None;
                    i = k;
                    continue;
                }
            }
            i += 1;
            continue;
        }

        if *in_block_comment {
            if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '/' {
                *in_block_comment = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }

        if i + 1 < chars.len() && chars[i] == '/' && chars[i + 1] == '/' {
            break;
        }

        if i + 1 < chars.len() && chars[i] == '/' && chars[i + 1] == '*' {
            *in_block_comment = true;
            i += 2;
            continue;
        }

        if chars[i] == 'r' && (i == 0 || !is_ident_char_ch(chars[i - 1])) {
            let mut hashes = 0;
            let mut j = i + 1;
            while j < chars.len() && chars[j] == '#' {
                hashes += 1;
                j += 1;
            }
            if j < chars.len() && chars[j] == '"' {
                out.push(' ');
                *in_raw_string = Some(hashes);
                i = j + 1;
                continue;
            }
        }

        if chars[i] == '"' {
            out.push(' ');
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }

        out.push(chars[i]);
        i += 1;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_comments_and_string_literals() {
        let src = r#"
            // unsafe { let x = 1; }
            /* unsafe fn foo() {} */
            let s = "unsafe { something }";
            let unsafe_count = 0;
        "#;
        assert!(find_unsafe_lines(src).is_empty());
    }

    #[test]
    fn detects_real_unsafe_usage() {
        let src = r#"
            fn safe() {}
            unsafe fn danger() {}
            fn block() {
                unsafe { std::hint::unreachable_unchecked() }
            }
        "#;
        assert_eq!(find_unsafe_lines(src), vec![3, 5]);
    }
}
