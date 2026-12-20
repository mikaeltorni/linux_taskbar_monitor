//! Locate, extract, and replace whole top-level JavaScript functions by header marker.

pub(crate) fn find_js_function_bounds(
    content: &str,
    header_marker: &str,
) -> Option<(usize, usize)> {
    let start = content.find(header_marker)?;
    let brace_rel = content[start..].find('{')?;
    let brace_start = start + brace_rel;
    let mut depth = 0usize;
    let mut end = None;
    for (i, ch) in content[brace_start..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    end = Some(brace_start + i + 1);
                    break;
                }
            }
            _ => {}
        }
    }
    Some((start, end?))
}

/// Extract the full text (header through matching closing brace) of a
/// top-level function whose header matches `header_marker`.
///
/// Returns `None` under the same conditions as [`find_js_function_bounds`].
pub(crate) fn extract_js_function<'a>(content: &'a str, header_marker: &str) -> Option<&'a str> {
    let (start, end) = find_js_function_bounds(content, header_marker)?;
    Some(&content[start..end])
}

/// Replace a top-level `function name(...) { ... }` whose header matches
/// `header_marker` with `replacement` (full function text including braces).
///
/// Returns `None` when the header is absent or braces are unbalanced.
pub(crate) fn replace_js_function(
    content: &str,
    header_marker: &str,
    replacement: &str,
) -> Option<String> {
    let (start, end) = find_js_function_bounds(content, header_marker)?;
    let mut out = String::with_capacity(content.len() - (end - start) + replacement.len());
    out.push_str(&content[..start]);
    out.push_str(replacement);
    out.push_str(&content[end..]);
    Some(out)
}
