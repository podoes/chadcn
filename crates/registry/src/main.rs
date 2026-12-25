//! The `chadcn` command: arguments in, `chadcn_registry` calls, text or JSON out.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use chadcn_registry::{
    App, ChangeKind, Error, Init, catalog, check, describe, docs, find, look, mcp,
};

const USAGE: &str = "chadcn: a component library, and components you own

  chadcn init [--dir src/ui] [--theme neutral|warm]   set up the app in this directory
  chadcn eject <component>... [--with-users]          copy components here to change them
  chadcn remove <component>... [--force]              back to the library's; --force drops edits
  chadcn find <word>...                               which component, in which file
  chadcn list [--json]                                the components
  chadcn describe <component> [--json]                what one is for and how to use it
  chadcn diff                                         your edits and newer registry versions
  chadcn update                                       merge newer versions into your copies
  chadcn check [--json] [--fix] [dir]                 mistakes in the sources; default dir: src
  chadcn look <url|file.html|component> [--json]      open it headless: findings and screenshots
      [--width 390,1440] [--theme light|dark] [--compare image.png] [--out dir]
      [--browser path] [--base gallery-url] [--cookie name=value]... [--brief]
  chadcn docs --llm [--json]                          this app's components, for an agent
  chadcn mcp                                          serve these tools to an agent over stdio
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok((text, code)) => {
            // A closed pipe (`chadcn list | head`) is not a failure.
            let _ = std::io::stdout().write_all(text.as_bytes());
            ExitCode::from(code)
        }
        Err(error) => {
            let mut message = format!("error: {error}");
            let mut source = std::error::Error::source(&error);
            while let Some(cause) = source {
                message.push_str(&format!(": {cause}"));
                source = cause.source();
            }
            // Nothing to do if stderr is gone too.
            let _ = writeln!(std::io::stderr(), "{message}");
            ExitCode::FAILURE
        }
    }
}

/// The output and the exit code: 1 when there is something to fix, 2 for bad usage.
fn run(args: &[&str]) -> Result<(String, u8), Error> {
    let here = Path::new(".");
    let json = args.contains(&"--json");
    let rest: Vec<&str> = args.iter().copied().filter(|a| *a != "--json").collect();
    let mut out = String::new();
    let mut code = 0;
    match rest.as_slice() {
        ["init", options @ ..] => {
            let mut init = Init::default();
            let mut options = options.iter();
            while let Some(option) = options.next() {
                match (*option, options.next()) {
                    ("--dir", Some(dir)) => init.dir = Path::new(dir),
                    ("--theme", Some(theme)) => init.theme = theme,
                    _ => return Ok((USAGE.to_owned(), 2)),
                }
            }
            App::init(here, init)?;
            out = format!(
                "Wrote {}. Add to Cargo.toml the crates `chadcn`, `chadcn-components` and `maud`, \
                 declare `mod ui;`, use `ui::button::Button`, and serve `ui::ASSETS`.\n",
                init.dir.display()
            );
        }
        ["eject", names @ ..] if !names.is_empty() => out = eject(here, names)?,
        ["remove", names @ ..] if names.iter().any(|a| *a != "--force") => {
            let force = names.contains(&"--force");
            let names: Vec<&str> = names.iter().copied().filter(|a| *a != "--force").collect();
            for name in App::open(here)?.remove(&names, force)? {
                out.push_str(&format!(
                    "removed {name}: the app uses the library's again\n"
                ));
            }
        }
        ["find", words @ ..] if !words.is_empty() => {
            for hit in find(here, &words.join(" "))?.into_iter().take(5) {
                let ejected = if hit.ejected { " (ejected)" } else { "" };
                out.push_str(&format!(
                    "{:<12} {}:{}{ejected}  {}\n",
                    hit.name,
                    hit.file.display(),
                    hit.line,
                    hit.text
                ));
            }
            if out.is_empty() {
                out = "nothing matches; `chadcn list` shows the components\n".to_owned();
                code = 1;
            }
        }
        ["list"] if json => out = to_json(&catalog::manifest()),
        ["list"] => {
            for entry in catalog::manifest() {
                let purpose = describe(entry.name)?.purpose;
                out.push_str(&format!("{:<12} {purpose}\n", entry.name));
            }
        }
        ["describe", name] => {
            let d = docs::find_one(here, name)?;
            if json {
                out = to_json(&d);
            } else {
                out.push_str(&format!("{}: {}\n", d.name, d.purpose));
                for (title, list) in [
                    ("Use when", &d.use_when),
                    ("Use instead", &d.use_instead),
                    ("Accessibility", &d.accessibility),
                ] {
                    out.push_str(&format!("\n{title}\n"));
                    for item in list {
                        out.push_str(&format!("  - {item}\n"));
                    }
                }
                for ty in &d.types {
                    out.push_str(&format!("\n{}\n", ty.name));
                    for c in &ty.constructors {
                        let params: Vec<String> = c
                            .required
                            .iter()
                            .map(|p| format!("{}: {}", p.name, p.ty))
                            .collect();
                        out.push_str(&format!("  ::{}({})\n", c.name, params.join(", ")));
                    }
                    for p in &ty.properties {
                        out.push_str(&format!(
                            "  .{}({})  default: {}\n",
                            p.name,
                            p.types.join(", "),
                            p.default
                        ));
                    }
                }
                for example in &d.examples {
                    out.push_str(&format!("\nExample\n{example}"));
                }
            }
        }
        ["diff"] => {
            for change in App::open(here)?.diff()? {
                out.push_str(&format!(
                    "{}: {}\n{}",
                    change.file.display(),
                    kind(change.kind),
                    change.diff
                ));
                code = 1;
            }
        }
        ["update"] => {
            for change in App::open(here)?.update()? {
                out.push_str(&format!(
                    "{}: {}\n",
                    change.file.display(),
                    kind(change.kind)
                ));
                if change.kind == ChangeKind::Conflict {
                    code = 1;
                }
            }
        }
        ["check", options @ ..] => {
            let fix = options.contains(&"--fix");
            let dirs: Vec<&str> = options.iter().copied().filter(|o| *o != "--fix").collect();
            if dirs.len() > 1 || dirs.iter().any(|d| d.starts_with('-')) {
                return Ok((USAGE.to_owned(), 2));
            }
            let dir = Path::new(dirs.first().copied().unwrap_or("src"));
            let mut findings = check::run(dir)?;
            if fix {
                let made = check::fix(&findings)?;
                findings = check::run(dir)?;
                // Not on stdout: with `--json` that is the list alone.
                let _ = writeln!(std::io::stderr(), "fixed {made}");
            }
            code = u8::from(!findings.is_empty());
            if json {
                out = check::to_json(&findings) + "\n";
            } else {
                for finding in findings {
                    out.push_str(&format!("{finding}\n"));
                }
            }
        }
        ["look", target, options @ ..] => {
            let mut request = look::Request::new(target);
            let mut details = true;
            let mut options = options.iter();
            while let Some(option) = options.next() {
                if *option == "--brief" {
                    details = false;
                    continue;
                }
                let Some(value) = options.next() else {
                    return Ok((USAGE.to_owned(), 2));
                };
                match *option {
                    "--width" => {
                        for width in value.split(',') {
                            match width.parse() {
                                Ok(width @ 100..=4000) => request.widths.push(width),
                                _ => return Ok((USAGE.to_owned(), 2)),
                            }
                        }
                    }
                    "--theme" => request.theme = Some(value),
                    "--compare" => request.compare = Some(Path::new(value)),
                    "--out" => request.out = Some(Path::new(value)),
                    "--browser" => request.browser = Some(Path::new(value)),
                    "--base" => request.base = Some(value),
                    "--cookie" => request.cookies.push(value.parse()?),
                    _ => return Ok((USAGE.to_owned(), 2)),
                }
            }
            let report = look::look(here, &request)?;
            code = u8::from(report.has_findings());
            out = if json {
                to_json(&report)
            } else {
                report.to_text(details)
            };
        }
        ["docs", "--llm"] => {
            out = if json {
                to_json(&docs::all(here)?)
            } else {
                docs::for_llm(here)?
            };
        }
        // Answers as requests arrive, so it writes stdout itself.
        ["mcp"] => mcp::serve(here, std::io::stdin().lock(), std::io::stdout().lock()).map_err(
            |source| Error::Io {
                path: "stdio".into(),
                source,
            },
        )?,
        [] | ["help" | "--help" | "-h"] => out = USAGE.to_owned(),
        _ => return Ok((USAGE.to_owned(), 2)),
    }
    Ok((out, code))
}

fn eject(here: &Path, names: &[&str]) -> Result<String, Error> {
    let with_users = names.contains(&"--with-users");
    let names: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| *n != "--with-users")
        .collect();
    let done = App::open(here)?.eject(&names, with_users)?;
    Ok(done.report(&format!("chadcn eject {} --with-users", names.join(" "))))
}

fn kind(kind: ChangeKind) -> &'static str {
    match kind {
        ChangeKind::Edited => "edited by you",
        ChangeKind::Outdated => "newer version in the registry",
        ChangeKind::Diverged => "edited by you, and newer in the registry",
        ChangeKind::Conflict => "merged with conflicts, fix the markers",
        ChangeKind::Updated => "updated",
        ChangeKind::Added => "new from the registry",
        ChangeKind::Dropped => "dropped by the registry and not edited; `update` deletes it",
        ChangeKind::Detached => {
            "dropped by the registry but edited by you; the file stays, out of mod.rs"
        }
        ChangeKind::Retired => "the registry no longer has this component; yours stays",
        _ => "changed",
    }
}

fn to_json(value: &impl serde::Serialize) -> String {
    // Only types with string keys are passed here, which always serialise.
    let mut text = serde_json::to_string_pretty(value).expect("serialisable");
    text.push('\n');
    text
}
