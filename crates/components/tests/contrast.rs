//! WCAG 2.2 AA contrast for every theme, light and dark: 4.5:1 for text, 3:1 for the
//! outline of a control, a status mark and the focus ring.

use std::collections::HashMap;

const THEMES: [(&str, &str); 2] = [
    ("neutral", include_str!("../themes/neutral.css")),
    ("warm", include_str!("../themes/warm.css")),
];

/// Surfaces text and controls sit on.
/// A theme without a `sidebar` colour draws it as `surface`.
const GROUNDS: [&str; 5] = ["bg", "surface", "raised", "field", "sidebar"];

type Rgb = [f64; 3];

fn hex(value: &str) -> (Rgb, f64) {
    let value = value
        .trim()
        .strip_prefix('#')
        .expect("themes use hex colours");
    let byte =
        |at: usize| f64::from(u8::from_str_radix(&value[at..at + 2], 16).expect("hex")) / 255.0;
    let alpha = if value.len() == 8 { byte(6) } else { 1.0 };
    ([byte(0), byte(2), byte(4)], alpha)
}

fn tokens(css: &str, side: usize) -> HashMap<&str, (Rgb, f64)> {
    css.lines()
        .filter_map(|line| {
            let (name, value) = line
                .trim()
                .strip_prefix("--cn-")?
                .split_once(": light-dark(")?;
            let value = value.strip_suffix(");").expect("one token per line");
            let value = value.split(", ").nth(side).expect("two colours");
            Some((name, hex(value)))
        })
        .collect()
}

fn over((top, alpha): (Rgb, f64), ground: Rgb) -> Rgb {
    std::array::from_fn(|i| top[i] * alpha + ground[i] * (1.0 - alpha))
}

fn luminance(rgb: Rgb) -> f64 {
    let [r, g, b] = rgb.map(|c| {
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn ratio(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn every_theme_meets_aa() {
    let mut failures = Vec::new();
    for (theme, css) in THEMES {
        for (side, mode) in ["light", "dark"].into_iter().enumerate() {
            let t = tokens(css, side);
            let mut check = |fg: &str, bg: &str, tint: Option<&str>, min: f64| {
                let ground = t[bg].0;
                let ground = tint.map_or(ground, |tint| over(t[tint], ground));
                let got = ratio(over(t[fg], ground), ground);
                if got < min {
                    let on = tint.unwrap_or(bg);
                    failures.push(format!(
                        "{theme} {mode}: {fg} on {on} over {bg} is {got:.2}, needs {min}"
                    ));
                }
            };
            for ground in GROUNDS.into_iter().filter(|g| t.contains_key(g)) {
                for text in [
                    "ink",
                    "ink-strong",
                    "ink-muted",
                    "action-text",
                    "danger-text",
                    "warning-text",
                ] {
                    check(text, ground, None, 4.5);
                }
                for mark in [
                    "edge", "focus", "success", "warning", "danger", "data-1", "data-2",
                ] {
                    check(mark, ground, None, 3.0);
                }
                check("ink", ground, Some("hover"), 4.5);
                check("ink", ground, Some("selected"), 4.5);
                check("ink", ground, Some("action-soft"), 4.5);
                check("danger-text", ground, Some("danger-soft"), 4.5);
            }
            check("on-action", "action", None, 4.5);
            check("on-action", "action-hover", None, 4.5);
            check("on-danger", "danger", None, 4.5);
            check("on-danger", "danger-hover", None, 4.5);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
