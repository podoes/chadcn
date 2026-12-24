//! Components copied into an application, and kept up to date.
//!
//! An app holds `chadcn.json` (where the files are, and the hash of each as installed)
//! and `.chadcn/base/` (the installed text itself). With the old text at hand, an update
//! of an edited file is an ordinary three way merge.

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::Error;
use crate::catalog::{self, BASE, Component, hex};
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
    /// The component gained this file, or a dependency; `update` installs it.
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

/// An application that owns copies of components.
#[derive(Debug)]
pub struct App {
    root: PathBuf,
    config: Config,
}

impl App {
    /// Sets `root` up: the theme, the shared files and `ui/mod.rs`.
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
        app.install(BASE.name, BASE.files())?;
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

    /// Copies components and what they depend on. Installed ones are left alone.
    /// Returns the names that were added.
    ///
    /// # Errors
    /// If a name is unknown, a file is in the way, or a file cannot be written.
    pub fn add(&mut self, names: &[&str]) -> Result<Vec<&'static str>, Error> {
        let mut pending: Vec<&'static Component> = names
            .iter()
            .map(|n| catalog::component(n))
            .collect::<Result<_, _>>()?;
        let mut added = Vec::new();
        while let Some(component) = pending.pop() {
            if self.config.components.contains_key(component.name)
                || added.contains(&component.name)
            {
                continue;
            }
            for dependency in component.dependencies() {
                pending.push(catalog::component(dependency)?);
            }
            self.install(component.name, component.files())?;
            added.push(component.name);
        }
        self.finish()?;
        added.sort_unstable();
        Ok(added)
    }

    /// The directory the components are copied into.
    #[must_use]
    pub fn components_dir(&self) -> PathBuf {
        let dir = self.root.join(&self.config.dir);
        // Comparable with canonical source paths; it may have been deleted.
        dir.canonicalize().unwrap_or(dir)
    }

    /// The installed components, without `theme` and `base`.
    pub fn installed(&self) -> impl Iterator<Item = &str> {
        self.config
            .components
            .keys()
            .map(String::as_str)
            .filter(|name| !matches!(*name, "theme" | "base"))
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

    /// Brings the app up to the registry: untouched files are replaced, edited ones
    /// merged (a merge that cannot be done leaves conflict markers), files and
    /// dependencies a component gained are installed, and files it lost are deleted
    /// unless the app edited them.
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

    /// Every file that is installed or that the registry would install for what is
    /// installed, by component.
    fn tracked(&self) -> Result<Vec<Tracked>, Error> {
        let mut names: BTreeSet<String> = self.config.components.keys().cloned().collect();
        let mut pending: Vec<&'static Component> = self
            .installed()
            .filter_map(|name| catalog::component(name).ok())
            .collect();
        while let Some(component) = pending.pop() {
            for dependency in component.dependencies() {
                if names.insert(dependency.to_owned()) {
                    pending.push(catalog::component(dependency)?);
                }
            }
        }

        let mut tracked = Vec::new();
        for component in names {
            let mut installed = self
                .config
                .components
                .get(&component)
                .cloned()
                .unwrap_or_default();
            let upstream = match component.as_str() {
                "theme" => Some(vec![(
                    THEME.to_owned(),
                    catalog::theme(&self.config.theme)?.into(),
                )]),
                "base" => Some(BASE.files()),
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
        let dir = self.root.join(&self.config.dir);
        write(&dir.join("mod.rs"), &self.module())?;
        let path = self.root.join(CONFIG);
        let text = serde_json::to_string_pretty(&self.config).map_err(|source| Error::Config {
            path: path.clone(),
            source,
        })?;
        write(&path, &(text + "\n"))
    }

    /// The app's stylesheets as `ui::CSS` serves them: the theme first.
    ///
    /// # Errors
    /// If a file cannot be read.
    pub fn stylesheet(&self) -> Result<String, Error> {
        let mut css = read(&self.local(THEME))?;
        for file in self.installed_files(".css") {
            css.push_str(&read(&self.local(file))?);
        }
        Ok(css)
    }

    /// The app's scripts as `ui::JS` serves them.
    ///
    /// # Errors
    /// If a file cannot be read.
    pub fn script(&self) -> Result<String, Error> {
        self.installed_files(".js")
            .into_iter()
            .map(|file| read(&self.local(file)))
            .collect()
    }

    /// The app's theme.
    ///
    /// # Errors
    /// If it cannot be read.
    pub fn theme(&self) -> Result<String, Error> {
        read(&self.local(THEME))
    }

    /// The description of the app's copy of the component called `name`.
    ///
    /// # Errors
    /// If there is no such component, or the copy cannot be read or is not Rust.
    pub fn describe(&self, name: &str) -> Result<Description, Error> {
        let component = catalog::component(name)?;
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

    /// The installed files with `extension`, the shared one first, without the theme.
    fn installed_files(&self, extension: &str) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .config
            .components
            .values()
            .flat_map(BTreeMap::keys)
            .map(String::as_str)
            .filter(|file| file.ends_with(extension) && *file != THEME)
            .collect();
        names.sort_by_key(|name| (!name.starts_with("base."), *name));
        names
    }

    fn module(&self) -> String {
        let mut out = String::from(
            "//! chadcn components, copied in and yours to change. `chadcn add` rewrites this \
             file.\n#![allow(\n    dead_code,\n    unused_imports,\n    unreachable_pub,\n    \
             rustdoc::broken_intra_doc_links,\n    reason = \"an app uses the parts it needs\"\n\
             )]\n\n",
        );
        for file in self.installed_files(".rs") {
            out.push_str(&format!("pub mod {};\n", file.trim_end_matches(".rs")));
        }
        out.push_str("\n/// Every stylesheet, the theme first. Serve it as one file.\n");
        out.push_str(&format!(
            "pub const CSS: &str = concat!(\n    include_str!(\"{THEME}\"),\n"
        ));
        for file in self.installed_files(".css") {
            out.push_str(&format!("    include_str!(\"{file}\"),\n"));
        }
        out.push_str(");\n\n/// Every script. Serve it as one file and load it with `defer`.\n");
        out.push_str("pub const JS: &str = concat!(\n");
        for file in self.installed_files(".js") {
            out.push_str(&format!("    include_str!(\"{file}\"),\n"));
        }
        out.push_str(
            ");\n\n/// Changes when a style or script does: put it in their URLs.\n\
             pub const VERSION: u64 = chadcn::fingerprint(CSS) ^ chadcn::fingerprint(JS);\n\n\
             #[cfg(test)]\nmod test {\n    #[test]\n    fn classes_and_tokens_are_defined() {\n        \
             let src = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/src\");\n        \
             let found = chadcn::check::app(src.as_ref(), &[]).expect(\"src is readable\");\n        \
             let lines: Vec<String> = found.iter().map(ToString::to_string).collect();\n        \
             assert!(lines.is_empty(), \"{}\", lines.join(\"\\n\"));\n    }\n}\n",
        );
        out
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
