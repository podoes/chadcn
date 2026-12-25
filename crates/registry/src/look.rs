//! What `chadcn look` can be pointed at: an address, a component of the gallery, or a
//! piece of HTML that gets the app's own styles and scripts.

use std::path::Path;

use chadcn_look::{Cookie, Options, Page, Report, Scheme};

use crate::{App, Error, catalog};

/// Where the gallery of this repository listens.
pub const GALLERY: &str = "http://127.0.0.1:4600";

/// A look to take.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct Request<'a> {
    /// A URL, an `.html` file or a component name.
    pub target: &'a str,
    /// Window widths; 390 and 1440 if empty, or the reference image's width.
    pub widths: Vec<u32>,
    /// `light` or `dark`; for a component also a gallery theme such as `warm-dark`.
    pub theme: Option<&'a str>,
    /// A PNG to compare with.
    pub compare: Option<&'a Path>,
    /// Where screenshots go; a directory under the system's temporary one by default.
    pub out: Option<&'a Path>,
    /// Where the gallery is; [`GALLERY`] by default.
    pub base: Option<&'a str>,
    /// The browser to drive.
    pub browser: Option<&'a Path>,
    /// Sent to the host that is looked at.
    pub cookies: Vec<Cookie>,
}

impl<'a> Request<'a> {
    /// A look at `target` with every choice left as it is.
    #[must_use]
    pub fn new(target: &'a str) -> Self {
        Self {
            target,
            ..Self::default()
        }
    }
}

fn is_url(target: &str) -> bool {
    ["http://", "https://", "file:", "data:"]
        .iter()
        .any(|scheme| target.starts_with(scheme))
}

fn file_url(path: &Path) -> Result<String, Error> {
    let path = path.canonicalize().map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let escaped = path
        .to_string_lossy()
        .replace('%', "%25")
        .replace('#', "%23")
        .replace('?', "%3F")
        .replace(' ', "%20");
    Ok(format!("file://{escaped}"))
}

fn scheme(theme: Option<&str>) -> Result<Option<Scheme>, Error> {
    let Some(theme) = theme else { return Ok(None) };
    match theme.rsplit('-').next() {
        Some("light") => Ok(Some(Scheme::Light)),
        Some("dark") => Ok(Some(Scheme::Dark)),
        _ => Err(Error::BadRequest(format!(
            "there is no theme `{theme}`; use light, dark, or a gallery theme such as warm-dark"
        ))),
    }
}

/// A document around `body` with the styles and scripts of the app in `root`.
///
/// # Errors
/// If there is no app there or its files cannot be read.
pub fn page_around(root: &Path, body: &str) -> Result<String, Error> {
    let app = App::open(root)?;
    Ok(format!(
        "<!doctype html>\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" \
         content=\"width=device-width, initial-scale=1\">\n<title>snippet</title>\n\
         <style>{}</style>\n<body>\n<main>\n{body}\n</main>\n<script>{}</script>\n",
        app.stylesheet()?,
        app.script()?,
    ))
}

/// The address to open for `request`, writing the page for an HTML fragment first.
fn address(root: &Path, request: &Request<'_>, out: &Path) -> Result<String, Error> {
    let target = request.target;
    if is_url(target) {
        return Ok(target.to_owned());
    }
    let path = root.join(target);
    if path.is_file() {
        let text = std::fs::read_to_string(&path).map_err(|source| Error::Io {
            path: path.clone(),
            source,
        })?;
        if text.to_ascii_lowercase().contains("<html") {
            return file_url(&path);
        }
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let wrapped = out.join(format!("{name}.html"));
        let document = page_around(root, &text)?;
        std::fs::create_dir_all(out)
            .and_then(|()| std::fs::write(&wrapped, document))
            .map_err(|source| Error::Io {
                path: wrapped.clone(),
                source,
            })?;
        return file_url(&wrapped);
    }
    let component = catalog::component(target).map_err(|_| {
        Error::BadRequest(format!(
            "`{target}` is not a URL, an HTML file or a component"
        ))
    })?;
    let base = request.base.unwrap_or(GALLERY).trim_end_matches('/');
    let theme = match request.theme {
        Some(side @ ("light" | "dark")) => format!("?theme=neutral-{side}"),
        Some(theme) => format!("?theme={theme}"),
        None => String::new(),
    };
    Ok(format!("{base}/c/{}{theme}", component.name))
}

/// Takes the look.
///
/// # Errors
/// If the target or theme is unknown, there is no browser, or the page cannot be loaded.
pub fn look(root: &Path, request: &Request<'_>) -> Result<Report, Error> {
    let mut options = Options::default();
    options.scheme = scheme(request.theme)?;
    options.cookies.clone_from(&request.cookies);
    if let Some(out) = request.out {
        options.out = out.to_path_buf();
    }
    options.reference = request.compare.map(|p| root.join(p));
    if !request.widths.is_empty() {
        options.widths.clone_from(&request.widths);
    } else if let Some(reference) = &options.reference {
        options.widths = vec![chadcn_look::png_width(reference)?];
    }
    let url = address(root, request, &options.out)?;
    let browser = chadcn_look::find(request.browser)?;
    let mut page = Page::open(&browser)?;
    Ok(chadcn_look::inspect(&mut page, &url, &options)?)
}
