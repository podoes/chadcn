use std::fmt::Write as _;

/// `value` as a single-quoted JavaScript string, for data inside a Datastar expression.
///
/// ```
/// assert_eq!(chadcn::js_string("a'b"), r"'a\'b'");
/// ```
#[must_use]
pub fn js_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('\'');
    for c in value.chars() {
        match c {
            '\\' | '\'' => out.extend(['\\', c]),
            // Line ends would end the literal; `<` keeps `</script>` out of inline scripts.
            '\n' | '\r' | '<' | '\u{2028}' | '\u{2029}' => {
                write!(out, "\\u{:04x}", u32::from(c)).expect("writing into a String cannot fail");
            }
            _ => out.push(c),
        }
    }
    out.push('\'');
    out
}

/// A stable 64-bit content hash (FNV-1a), for cache-busting asset URLs and for telling
/// versions of a component apart. Not for security.
///
/// ```
/// assert_eq!(chadcn::fingerprint(""), 0xcbf2_9ce4_8422_2325);
/// ```
#[must_use]
pub const fn fingerprint(content: &str) -> u64 {
    let bytes = content.as_bytes();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut i = 0;
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u64).wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    hash
}
