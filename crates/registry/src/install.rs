//! An application's `ui` module: the library, and the components it ejected to change.
//!
//! An app holds `chadcn.json` (where the files are, and the hash of each as installed)
//! and `.chadcn/base/` (the installed text itself). With the old text at hand, an update
//! of an edited file is an ordinary three way merge.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use chadcn::Part;
use chadcn_components::PARTS;
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::catalog::{self, Component, hex};
use crate::description::{self, Description};

pub(crate) const CONFIG: &str = "chadcn.json";
const STORE: &str = ".chadcn/base";
const THEME: &str = chadcn::check::THEME_FILE;

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    dir: PathBuf,
    theme: String,
    /// Component name to file name to the hash of what was installed.
    components: BTreeMap<String, BTreeMap<String, String>>,
}

/// How `init` sets an app up.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Init<'a> {
    /// Where the components go, relative to the app.
    pub dir: &'a Path,
    /// The theme to start from.
    pub theme: &'a str,
}

impl Default for Init<'static> {
    fn default() -> Self {
        Self {
            dir: Path::new("src/ui"),
            theme: "neutral",
        }
    }
}

/// What differs about one installed file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChangeKind {
    /// The app edited it; the registry did not.
    Edited,
    /// The registry has a newer version; the app did not edit it.
    Outdated,
    /// Both changed.
    Diverged,
    /// Both changed and the merge left conflict markers (after `update`).
    Conflict,
    /// Updated or merged cleanly (after `update`).
    Updated,
    /// The component gained this file; `update` installs it.
    Added,
    /// The component lost this file and the app did not edit it; `update` deletes it.
    Dropped,
    /// The component lost this file but the app edited it: it stays on disk and leaves
    /// `chadcn.json` and `mod.rs`.
    Detached,
    /// The registry no longer has the whole component; the app keeps it.
    Retired,
}

/// One file that is not as installed, or what `update` did to it.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Change {
    /// The component.
    pub component: String,
    /// The file.
    pub file: PathBuf,
    /// What differs.
    pub kind: ChangeKind,
    /// Unified diffs for `diff`; empty after `update`.
    pub diff: String,
}

/// A file as `diff` and `update` see it.
struct Tracked {
    component: String,
    file: String,
    state: State,
}

enum State {
    /// Installed, and the registry still has it.
    Both { installed: String, upstream: String },
    /// The component gained it.
    Added { upstream: String },
    /// The component lost it.
    Gone { installed: String },
    /// The registry lost the whole component.
    Retired,
}

/// What `update` does with one file.
enum Step {
    Keep,
    Write { content: String, upstream: String },
    Delete,
    Forget,
}

/// What [`App::eject`] did.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Ejected {
    /// The components copied now.
    pub added: Vec<&'static str>,
    /// Library components that use one of them and still use the library's.
    pub users: Vec<&'static str>,
}

impl Ejected {
    /// What to tell whoever asked; `with_users` is how they ask for the users too.
    #[must_use]
    pub fn report(&self, with_users: &str) -> String {
        let mut out = String::new();
        for name in &self.added {
            out.push_str(&format!("ejected {name}\n"));
        }
        if !self.users.is_empty() {
            out.push_str(&format!(
                "{} use the Rust code of what you ejected, and in the library they keep the \
                 library's: a change to its markup or behaviour does not show in them (a style \
                 change does).\nTo take them too: {with_users}\n",
                self.users.join(", "),
            ));
        }
        if out.is_empty() {
            out.push_str("already ejected\n");
        }
        out
    }
}

/// An application that uses the library and may own copies of components.
#[derive(Debug)]
pub struct App {
    root: PathBuf,
    config: Config,
}

impl App {
    /// Sets `root` up: the theme and `ui/mod.rs`, which re-exports the library.
    ///
    /// # Errors
    /// If it is already set up, the theme is unknown, or a file cannot be written.
    pub fn init(root: &Path, options: Init<'_>) -> Result<Self, Error> {
        let path = root.join(CONFIG);
        if path.exists() {
            return Err(Error::AlreadyInitialised(path));
        }
        let theme = catalog::theme(options.theme)?;
        let mut app = Self {
            root: root.to_path_buf(),
            config: Config {
                dir: options.dir.to_path_buf(),
                theme: options.theme.to_owned(),
                components: BTreeMap::new(),
            },
        };
        app.install("theme", vec![(THEME.to_owned(), theme.into())])?;
        app.finish()?;
        Ok(app)
    }

    /// Opens an app that was set up with [`App::init`].
    ///
    /// # Errors
    /// If `chadcn.json` is missing or unreadable.
    pub fn open(root: &Path) -> Result<Self, Error> {
        let path = root.join(CONFIG);
        let text = match std::fs::read_to_string(&path) {
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return Err(Error::NotInitialised(root.to_path_buf()));
            }
            other => other.map_err(|source| io(&path, source))?,
        };
        let config =
            serde_json::from_str(&text).map_err(|source| Error::Config { path, source })?;
        Ok(Self {
            root: root.to_path_buf(),
            config,
        })
    }

    /// Copies components into the app, whose `ui` module then uses the copies instead of
    /// the library's, under the same paths. Ejected ones are left alone.
    ///
    /// A library component that uses an ejected one still uses the library's;
    /// `with_users` ejects those too.
    ///
    /// # Errors
    /// If a name is unknown, a file is in the way, or a file cannot be written.
    pub fn eject(&mut self, names: &[&str], with_users: bool) -> Result<Ejected, Error> {
        let mut all: Vec<&'static Component> = names
            .iter()
            .map(|n| catalog::component(n))
            .collect::<Result<_, _>>()?;
        let asked = all.len();
        let mut i = 0;
        while i < all.len() {
            for user in all[i].users() {
                if !all.iter().any(|c| c.name == user.name) {
                    all.push(user);
                }
            }
            i += 1;
        }
        let (targets, users) = all.split_at(if with_users { all.len() } else { asked });
        let mut added = Vec::new();
        for component in targets {
            if !self.config.components.contains_key(component.name) {
                self.install(component.name, component.files())?;
                added.push(component.name);
            }
        }
        self.finish()?;
        added.sort_unstable();
        let mut users: Vec<&'static str> = users
            .iter()
            .map(|c| c.name)
            .filter(|name| !self.config.components.contains_key(*name))
            .collect();
        users.sort_unstable();
        Ok(Ejected { added, users })
    }

    /// The directory of the `ui` module.
    #[must_use]
    pub fn components_dir(&self) -> PathBuf {
        let dir = self.root.join(&self.config.dir);
        // Comparable with canonical source paths; it may have been deleted.
        dir.canonicalize().unwrap_or(dir)
    }

    /// Every file an eject can write.
    pub(crate) fn writes(&self) -> Vec<PathBuf> {
        let dir = self.root.join(&self.config.dir);
        let mut paths = vec![dir.join("mod.rs"), self.root.join(CONFIG)];
        for component in &catalog::COMPONENTS {
            for (file, _) in component.files() {
                paths.push(dir.join(&file));
                paths.push(self.base(&file));
            }
        }
        paths
    }

    /// The ejected components.
    pub fn ejected(&self) -> impl Iterator<Item = &str> {
        self.config
            .components
            .keys()
            .map(String::as_str)
            .filter(|name| *name != "theme")
    }

    /// Puts ejected components back to the library's: deletes the copies, and `ui` uses
    /// the library under the same paths again. Files the app added to a component's folder
    /// stay.
    ///
    /// Every name is checked before the first file is deleted.
    ///
    /// # Errors
    /// If a name was not ejected, a copy was changed (or the registry no longer has the
    /// component) without `force`, or a file cannot be read or deleted.
    pub fn remove(&mut self, names: &[&str], force: bool) -> Result<Vec<String>, Error> {
        let mut found = Vec::with_capacity(names.len());
        for name in names {
            let name = name.replace('-', "_");
            let Some(files) = self
                .config
                .components
                .get(&name)
                .filter(|_| name != "theme")
            else {
                return Err(Error::NotEjected(name));
            };
            if !force {
                if catalog::component(&name).is_err() {
                    return Err(Error::Gone(name));
                }
                for (file, installed) in files {
                    let local = self.local(file);
                    match std::fs::read_to_string(&local) {
                        Ok(text) if hex(&text) != *installed => return Err(Error::Changed(local)),
                        Ok(_) => {}
                        Err(e) if e.kind() == ErrorKind::NotFound => {}
                        Err(source) => return Err(io(&local, source)),
                    }
                }
            }
            if !found.contains(&name) {
                found.push(name);
            }
        }
        for name in &found {
            let files = self.config.components.remove(name).unwrap_or_default();
            for file in files.keys() {
                remove(&self.local(file))?;
                remove(&self.base(file))?;
            }
            // Only an empty folder goes; a failure means the app keeps something there.
            let _ = std::fs::remove_dir(self.local(name));
            let _ = std::fs::remove_dir(self.base(name));
        }
        self.finish()?;
        Ok(found)
    }

    /// Where the app's own files and the registry differ.
    ///
    /// # Errors
    /// If a file cannot be read or `git` cannot run.
    pub fn diff(&self) -> Result<Vec<Change>, Error> {
        let mut changes = Vec::new();
        for Tracked {
            component,
            file,
            state,
        } in self.tracked()?
        {
            let local = self.local(&file);
            let base = self.base(&file);
            let mut diff = String::new();
            let kind = match state {
                State::Added { .. } => ChangeKind::Added,
                State::Retired => ChangeKind::Retired,
                State::Gone { installed } => gone(&local, &installed)?,
                State::Both {
                    installed,
                    upstream,
                } => {
                    let edited = hex(&read(&local)?) != installed;
                    let outdated = hex(&upstream) != installed;
                    if edited {
                        diff.push_str("# your changes since it was installed\n");
                        diff.push_str(&git_diff(&base, &local)?);
                    }
                    if outdated {
                        diff.push_str("# changes in the registry since it was installed\n");
                        diff.push_str(
                            &self.with_newer(&file, &upstream, |newer| git_diff(&base, newer))?,
                        );
                    }
                    match (edited, outdated) {
                        (false, false) => continue,
                        (true, false) => ChangeKind::Edited,
                        (false, true) => ChangeKind::Outdated,
                        (true, true) => ChangeKind::Diverged,
                    }
                }
            };
            changes.push(Change {
                component,
                file: local,
                kind,
                diff,
            });
        }
        Ok(changes)
    }

    /// Brings the ejected files up to the registry: untouched files are replaced, edited
    /// ones merged (a merge that cannot be done leaves conflict markers), files a
    /// component gained are installed, and files it lost are deleted unless the app edited
    /// them.
    ///
    /// Everything is worked out before the first write, so an error leaves the app as
    /// it was.
    ///
    /// # Errors
    /// If a file cannot be read or written, a new file is in the way of one of the app's
    /// own, or `git` cannot run or fails to merge.
    pub fn update(&mut self) -> Result<Vec<Change>, Error> {
        let mut plan = Vec::new();
        for Tracked {
            component,
            file,
            state,
        } in self.tracked()?
        {
            let local = self.local(&file);
            let (kind, step) = match state {
                State::Retired => (ChangeKind::Retired, Step::Keep),
                State::Gone { installed } => match gone(&local, &installed)? {
                    ChangeKind::Dropped => (ChangeKind::Dropped, Step::Delete),
                    kind => (kind, Step::Forget),
                },
                State::Added { upstream } => {
                    if std::fs::read_to_string(&local).is_ok_and(|there| there != upstream) {
                        return Err(Error::Occupied(local));
                    }
                    let content = upstream.clone();
                    (ChangeKind::Added, Step::Write { content, upstream })
                }
                State::Both {
                    installed,
                    upstream,
                } => {
                    if hex(&upstream) == installed {
                        continue;
                    }
                    let (content, kind) = if hex(&read(&local)?) == installed {
                        (upstream.clone(), ChangeKind::Updated)
                    } else {
                        self.with_newer(&file, &upstream, |newer| {
                            merge(&local, &self.base(&file), newer)
                        })?
                    };
                    (kind, Step::Write { content, upstream })
                }
            };
            plan.push((component, file, kind, step));
        }

        let mut changes = Vec::with_capacity(plan.len());
        for (component, file, kind, step) in plan {
            let local = self.local(&file);
            match step {
                Step::Keep => {}
                Step::Write { content, upstream } => {
                    write(&local, &content)?;
                    write(&self.base(&file), &upstream)?;
                    self.config
                        .components
                        .entry(component.clone())
                        .or_default()
                        .insert(file, hex(&upstream));
                }
                Step::Delete | Step::Forget => {
                    if matches!(step, Step::Delete) {
                        remove(&local)?;
                    }
                    remove(&self.base(&file))?;
                    if let Some(files) = self.config.components.get_mut(&component) {
                        files.remove(&file);
                    }
                }
            }
            changes.push(Change {
                component,
                file: local,
                kind,
                diff: String::new(),
            });
        }
        self.finish()?;
        Ok(changes)
    }

    /// Every file that is installed or that the registry has for an installed component.
    fn tracked(&self) -> Result<Vec<Tracked>, Error> {
        let mut tracked = Vec::new();
        for (component, installed) in &self.config.components {
            let mut installed = installed.clone();
            let upstream = match component.as_str() {
                "theme" => Some(vec![(
                    THEME.to_owned(),
                    catalog::theme(&self.config.theme)?.into(),
                )]),
                name => catalog::component(name).ok().map(Component::files),
            };
            let Some(upstream) = upstream else {
                tracked.extend(installed.into_keys().map(|file| Tracked {
                    component: component.clone(),
                    file,
                    state: State::Retired,
                }));
                continue;
            };
            for (file, content) in upstream {
                let upstream = content.into_owned();
                let state = match installed.remove(&file) {
                    Some(installed) => State::Both {
                        installed,
                        upstream,
                    },
                    None => State::Added { upstream },
                };
                tracked.push(Tracked {
                    component: component.clone(),
                    file,
                    state,
                });
            }
            tracked.extend(installed.into_iter().map(|(file, installed)| Tracked {
                component: component.clone(),
                file,
                state: State::Gone { installed },
            }));
        }
        Ok(tracked)
    }

    fn local(&self, file: &str) -> PathBuf {
        self.root.join(&self.config.dir).join(file)
    }

    fn base(&self, file: &str) -> PathBuf {
        self.root.join(STORE).join(file)
    }

    /// Runs `action` with the registry's version of `file` written beside the base.
    fn with_newer<T>(
        &self,
        file: &str,
        content: &str,
        action: impl FnOnce(&Path) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let newer = self.base(&format!("{file}.new"));
        write(&newer, content)?;
        let result = action(&newer);
        remove(&newer)?;
        result
    }

    fn install(
        &mut self,
        component: &str,
        files: Vec<(String, std::borrow::Cow<'_, str>)>,
    ) -> Result<(), Error> {
        let dir = self.root.join(&self.config.dir);
        if let Some((name, _)) = files.iter().find(|(name, content)| {
            std::fs::read_to_string(dir.join(name)).is_ok_and(|there| there != **content)
        }) {
            return Err(Error::Occupied(dir.join(name)));
        }
        let mut hashes = BTreeMap::new();
        for (name, content) in files {
            write(&dir.join(&name), &content)?;
            write(&self.root.join(STORE).join(&name), &content)?;
            hashes.insert(name, hex(&content));
        }
        self.config.components.insert(component.to_owned(), hashes);
        Ok(())
    }

    /// Writes `mod.rs` and `chadcn.json` for what is installed.
    fn finish(&self) -> Result<(), Error> {
        write(
            &self.root.join(&self.config.dir).join("mod.rs"),
            &self.module(),
        )?;
        let path = self.root.join(CONFIG);
        let text = serde_json::to_string_pretty(&self.config).map_err(|source| Error::Config {
            path: path.clone(),
            source,
        })?;
        write(&path, &(text + "\n"))
    }

    /// The app's stylesheet as `ui::ASSETS` serves it: the theme, then each component's,
    /// the app's copy where it ejected one.
    ///
    /// # Errors
    /// If a file cannot be read.
    pub fn stylesheet(&self) -> Result<String, Error> {
        let mut css = self.theme()?;
        css.push_str(&self.assets(".css", |part| part.css)?);
        Ok(css)
    }

    /// The app's script as `ui::ASSETS` serves it.
    ///
    /// # Errors
    /// If a file cannot be read.
    pub fn script(&self) -> Result<String, Error> {
        self.assets(".js", |part| part.js)
    }

    /// The app's theme.
    ///
    /// # Errors
    /// If it cannot be read.
    pub fn theme(&self) -> Result<String, Error> {
        read(&self.local(THEME))
    }

    /// The component called `name` as this app has it: its copy if it ejected one.
    ///
    /// # Errors
    /// If there is no such component, or the copy cannot be read or is not Rust.
    pub fn describe(&self, name: &str) -> Result<Description, Error> {
        let component = catalog::component(name)?;
        if !self.config.components.contains_key(component.name) {
            return description::describe(component.name);
        }
        let mut rust = String::new();
        let mut css = None;
        for (file, _) in component.files() {
            match Path::new(&file).extension().and_then(|e| e.to_str()) {
                Some("rs") => rust = read(&self.local(&file))?,
                Some("css") => css = Some(read(&self.local(&file))?),
                _ => {}
            }
        }
        description::from_source(component, &rust, css.as_deref())
    }

    /// The files of one kind, in the order of `chadcn::Bundle`: the library's parts, each
    /// replaced by the app's copy where it ejected the component.
    fn assets(&self, extension: &str, part: fn(&Part) -> &'static str) -> Result<String, Error> {
        let own = |files: &BTreeMap<String, String>| {
            let file = files.keys().find(|file| file.ends_with(extension));
            file.map_or(Ok(String::new()), |file| read(&self.local(file)))
        };
        let mut out = String::new();
        for library in PARTS {
            match self.config.components.get(library.name) {
                Some(files) => out.push_str(&own(files)?),
                None => out.push_str(part(library)),
            }
        }
        // Copies of components the library no longer has.
        for (name, files) in &self.config.components {
            if name != "theme" && !PARTS.iter().any(|library| library.name == name) {
                out.push_str(&own(files)?);
            }
        }
        Ok(out)
    }

    fn module(&self) -> String {
        let mut modules = String::new();
        let mut parts = String::new();
        for (component, files) in &self.config.components {
            if component == "theme" {
                continue;
            }
            let file = |extension: &str| files.keys().find(|f| f.ends_with(extension));
            if let Some(rust) = file(".rs") {
                modules.push_str(&format!("\n#[path = \"{rust}\"]\npub mod {component};\n"));
            }
            let include = |extension: &str| {
                file(extension).map_or_else(
                    || "\"\"".to_owned(),
                    |file| format!("include_str!(\"{file}\")"),
                )
            };
            parts.push_str(&format!(
                "            chadcn::Part {{\n                name: \"{component}\",\n                \
                 css: {},\n                js: {},\n            }},\n",
                include(".css"),
                include(".js")
            ));
        }
        let own = if parts.is_empty() {
            "&[]".to_owned()
        } else {
            format!("&[\n{parts}        ]")
        };
        format!(
            r#"//! This app's components: the chadcn library, and the ones it ejected, which are in
//! the folders beside this file and yours to change. `chadcn` rewrites this file.
#![allow(
    dead_code,
    unused_imports,
    unreachable_pub,
    rustdoc::broken_intra_doc_links,
    reason = "an app uses the parts it needs"
)]

pub use chadcn_components::*;
{modules}
/// The stylesheet and the script, each component once: serve them as two files.
pub static ASSETS: std::sync::LazyLock<chadcn::Bundle> = std::sync::LazyLock::new(|| {{
    chadcn::Bundle::new(
        include_str!("{THEME}"),
        chadcn_components::PARTS,
        {own},
    )
}});

#[cfg(test)]
mod test {{
    #[test]
    fn classes_and_tokens_are_defined() {{
        let src = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let found =
            chadcn::check::app(src.as_ref(), &[&super::ASSETS.css]).expect("src is readable");
        let lines: Vec<String> = found.iter().map(ToString::to_string).collect();
        assert!(lines.is_empty(), "{{}}", lines.join("\\n"));
    }}
}}
"#
        )
    }
}

/// [`ChangeKind::Dropped`] if the file can go, [`ChangeKind::Detached`] if it was edited.
fn gone(local: &Path, installed: &str) -> Result<ChangeKind, Error> {
    Ok(match std::fs::read_to_string(local) {
        Ok(text) if hex(&text) != installed => ChangeKind::Detached,
        Ok(_) => ChangeKind::Dropped,
        Err(e) if e.kind() == ErrorKind::NotFound => ChangeKind::Dropped,
        Err(source) => return Err(io(local, source)),
    })
}

/// The three way merge of `local` and `newer` over `base`, without writing anything.
fn merge(local: &Path, base: &Path, newer: &Path) -> Result<(String, ChangeKind), Error> {
    let output = Command::new("git")
        .args([
            "merge-file",
            "-p",
            "-L",
            "yours",
            "-L",
            "installed",
            "-L",
            "chadcn",
        ])
        .args([local, base, newer])
        .output()
        .map_err(Error::Git)?;
    // The exit code is the number of conflicts, at most 127; above that, or a signal,
    // the merge did not happen.
    let kind = match output.status.code() {
        Some(0) => ChangeKind::Updated,
        Some(1..=127) => ChangeKind::Conflict,
        _ => {
            return Err(Error::Merge {
                path: local.to_path_buf(),
                reason: format!(
                    "{}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            });
        }
    };
    let content = String::from_utf8(output.stdout).map_err(|_| Error::Merge {
        path: local.to_path_buf(),
        reason: "the result is not UTF-8".to_owned(),
    })?;
    Ok((content, kind))
}

fn remove(path: &Path) -> Result<(), Error> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(io(path, e)),
        _ => Ok(()),
    }
}

/// The unified diff of two files; empty when they are equal.
fn git_diff(old: &Path, new: &Path) -> Result<String, Error> {
    let output = Command::new("git")
        .args(["diff", "--no-index", "--no-color", "--"])
        .args([old, new])
        .output()
        .map_err(Error::Git)?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn read(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|source| io(path, source))
}

fn write(path: &Path, content: &str) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| io(parent, source))?;
    }
    std::fs::write(path, content).map_err(|source| io(path, source))
}

fn io(path: &Path, source: std::io::Error) -> Error {
    Error::Io {
        path: path.to_path_buf(),
        source,
    }
}
