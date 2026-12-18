use std::borrow::Cow;

struct Frame {
    /// whether the enclosing block is being emitted
    parent_active: bool,
    /// whether any branch of this #if chain has already been chosen
    taken: bool,
    /// whether the current branch is being emitted
    active: bool,
}

/// Handles `#if NAME`, `#elif NAME`, `#else` and `#endif` (nestable).
/// `NAME` may be prefixed with `!`. `is_set` says whether a name is true.
///
/// Removed lines and the directive lines themselves become empty lines,
/// so GLSL compile errors still report the right line numbers.
/// Don't mix these with GLSL's own `#ifdef`/`#ifndef` blocks: the `#endif`
/// of a native block would be taken as ours.
///
/// Panics on unbalanced directives (the shaders are bundled assets,
/// so that's a bug, not a runtime condition).
pub fn preprocess_shader(source: &str, is_set: impl Fn(&str) -> bool) -> Cow<'_, str> {
    if !source.contains("#if") {
        return Cow::Borrowed(source);
    }

    let mut out = String::with_capacity(source.len());
    let mut stack: Vec<Frame> = Vec::new();

    for (i, line) in source.split_inclusive('\n').enumerate() {
        let n = i + 1;
        let active = stack.last().is_none_or(|f| f.active);
        let eol = if line.ends_with("\r\n") {
            "\r\n"
        } else if line.ends_with('\n') {
            "\n"
        } else {
            ""
        };

        let Some((directive, arg)) = parse_directive(line) else {
            out.push_str(if active { line } else { eol });
            continue;
        };

        match directive {
            "if" => {
                let cond = active && eval(arg, &is_set);
                stack.push(Frame { parent_active: active, taken: cond, active: cond });
            }
            "elif" => {
                let f = stack
                    .last_mut()
                    .unwrap_or_else(|| panic!("shader line {n}: #elif without #if"));
                let cond = f.parent_active && !f.taken && eval(arg, &is_set);
                f.active = cond;
                f.taken |= cond;
            }
            "else" => {
                let f = stack
                    .last_mut()
                    .unwrap_or_else(|| panic!("shader line {n}: #else without #if"));
                f.active = f.parent_active && !f.taken;
                f.taken = true;
            }
            "endif" => {
                stack
                    .pop()
                    .unwrap_or_else(|| panic!("shader line {n}: #endif without #if"));
            }
            _ => unreachable!(),
        }
        out.push_str(eol);
    }

    if !stack.is_empty() {
        panic!("shader: unterminated #if ({} still open)", stack.len());
    }
    Cow::Owned(out)
}

/// Returns (directive, rest of line) for our four directives only.
/// `#version`, `#define`, `#ifdef` etc. are left for GLSL.
fn parse_directive(line: &str) -> Option<(&str, &str)> {
    let rest = line.trim_start().strip_prefix('#')?.trim_start();
    let end = rest
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(rest.len());
    let (word, arg) = rest.split_at(end);
    matches!(word, "if" | "elif" | "else" | "endif").then_some((word, arg))
}

fn eval(arg: &str, is_set: &impl Fn(&str) -> bool) -> bool {
    let arg = arg.split("//").next().unwrap_or("").trim();
    match arg.strip_prefix('!') {
        Some(name) => !is_set(name.trim()),
        None => is_set(arg),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str, mac: bool) -> String {
        preprocess_shader(src, |n| n == "OS_MAC" && mac).into_owned()
    }

    #[test]
    fn picks_branches_and_keeps_line_count() {
        let src = r#"a
#if OS_MAC
mac
#elif !OS_MAC
other
#else
never
#endif
z
"#;
        assert_eq!(run(src, true), "a\n\nmac\n\n\n\n\n\nz\n");
        assert_eq!(run(src, false), "a\n\n\n\nother\n\n\n\nz\n");
    }

    #[test]
    fn nesting() {
        let src = r#"#if OS_MAC
#if !OS_MAC
x
#else
y
#endif
#else
z
#endif
"#;
        assert_eq!(run(src, true), "\n\n\n\ny\n\n\n\n\n");
        assert_eq!(run(src, false), "\n\n\n\n\n\n\nz\n\n");
    }

    #[test]
    fn no_directives_borrows() {
        assert!(matches!(preprocess_shader("void main(){}", |_| false), Cow::Borrowed(_)));
    }
}