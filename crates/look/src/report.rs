//! What a look at a page found, as data and as text.

use std::fmt::Write as _;
use std::path::PathBuf;

use serde::Serialize;

/// Everything seen at one address.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Report {
    /// The address that was opened.
    pub url: String,
    /// One view per width.
    pub views: Vec<View>,
}

/// The page at one width.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct View {
    /// The window's width in CSS pixels.
    pub width: u32,
    /// The window's height.
    pub height: u32,
    /// What is wrong.
    pub findings: Vec<Finding>,
    /// A PNG of the whole page.
    pub screenshot: PathBuf,
    /// The difference from the reference image, if one was given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub difference: Option<Difference>,
    /// What `Tab` reaches, in order.
    pub focus_order: Vec<String>,
    /// The accessibility tree, one line per node, with the component in brackets.
    pub tree: Vec<String>,
}

/// One thing that is wrong.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Finding {
    /// The rule's stable name.
    pub rule: String,
    /// A CSS selector for the element.
    pub selector: String,
    /// The nearest `data-ui`, if the element is in a component.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    /// What is wrong, in numbers.
    pub problem: String,
    /// What would likely fix it.
    pub fix: String,
}

/// How a screenshot differs from a reference image.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct Difference {
    /// The share of pixels that differ.
    pub percent: f64,
    /// Width and height of the screenshot.
    pub size: [u32; 2],
    /// Width and height of the reference.
    pub reference_size: [u32; 2],
    /// The largest changed areas, biggest first.
    pub regions: Vec<Region>,
    /// The screenshot faded, with changed pixels in magenta.
    pub picture: PathBuf,
}

/// An area that differs.
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Region {
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
    /// The element in the middle of it.
    pub selector: Option<String>,
}

impl Report {
    /// Whether any view has a finding.
    #[must_use]
    pub fn has_findings(&self) -> bool {
        self.views.iter().any(|v| !v.findings.is_empty())
    }

    /// Findings first, then the screenshot, then focus order and tree. `details` leaves
    /// the last two out when false, for a reader with little room.
    #[must_use]
    pub fn to_text(&self, details: bool) -> String {
        let mut out = format!("{}\n", self.url);
        // Writing to a `String` cannot fail.
        for view in &self.views {
            let _ = writeln!(
                out,
                "\n{}px: {}",
                view.width,
                match view.findings.len() {
                    0 => "no findings".to_owned(),
                    1 => "1 finding".to_owned(),
                    n => format!("{n} findings"),
                }
            );
            for f in &view.findings {
                let component = f
                    .component
                    .as_deref()
                    .map(|c| format!(" ({c})"))
                    .unwrap_or_default();
                let _ = writeln!(
                    out,
                    "  {}: {}{component}: {}; fix: {}",
                    f.rule, f.selector, f.problem, f.fix
                );
            }
            let _ = writeln!(out, "screenshot: {}", view.screenshot.display());
            if let Some(d) = &view.difference {
                let _ = writeln!(
                    out,
                    "compare: {}% of pixels differ; screenshot {}x{}, reference {}x{}; picture: {}",
                    d.percent,
                    d.size[0],
                    d.size[1],
                    d.reference_size[0],
                    d.reference_size[1],
                    d.picture.display()
                );
                for r in &d.regions {
                    let _ = writeln!(
                        out,
                        "  {}x{} at {},{} {}",
                        r.width,
                        r.height,
                        r.x,
                        r.y,
                        r.selector.as_deref().unwrap_or("")
                    );
                }
            }
            if details {
                let _ = writeln!(out, "focus order:");
                for (number, stop) in view.focus_order.iter().enumerate() {
                    let _ = writeln!(out, "  {}. {stop}", number + 1);
                }
                let _ = writeln!(out, "tree:");
                for line in &view.tree {
                    let _ = writeln!(out, "  {line}");
                }
            }
        }
        out
    }
}
