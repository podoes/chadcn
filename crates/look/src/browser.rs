//! A thin DevTools protocol client. The browser is started with `--remote-debugging-pipe`,
//! so there is no port for anything else to connect to and no websocket to speak.

use std::collections::VecDeque;
use std::fs::{DirBuilder, File};
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::{Cookie, Error, base64};

/// How long one protocol call or page load may take.
const TIMEOUT: Duration = Duration::from_secs(30);

const NAMES: [&str; 5] = [
    "chromium",
    "chromium-browser",
    "google-chrome-stable",
    "google-chrome",
    "chrome",
];

/// The browser to start: `explicit`, else `CHADCN_BROWSER`, else the first of the usual
/// names on `PATH`.
///
/// # Errors
/// [`Error::NoBrowser`].
pub fn find(explicit: Option<&Path>) -> Result<PathBuf, Error> {
    if let Some(path) = explicit {
        return if path.is_file() {
            Ok(path.to_path_buf())
        } else {
            Err(Error::NoBrowser(format!(
                "{} is not a file",
                path.display()
            )))
        };
    }
    if let Some(path) = std::env::var_os("CHADCN_BROWSER") {
        return find(Some(Path::new(&path)));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    NAMES
        .iter()
        .flat_map(|name| std::env::split_paths(&path).map(move |dir| dir.join(name)))
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| Error::NoBrowser(format!("none of {} is on PATH", NAMES.join(", "))))
}

/// One headless browser with its own temporary profile and one page. Dropping it stops the
/// browser and deletes the profile.
#[derive(Debug)]
pub struct Page {
    child: Child,
    input: ChildStdin,
    messages: Receiver<Value>,
    events: VecDeque<Value>,
    session: Option<String>,
    last_id: u64,
    profile: PathBuf,
}

impl Drop for Page {
    fn drop(&mut self) {
        // Nothing to do about a browser that is already gone or a profile that is locked.
        let _ = self.child.kill();
        let _ = self.child.wait();
        for _ in 0..20 {
            // Helper processes may still be writing for a moment.
            if std::fs::remove_dir_all(&self.profile).is_ok() || !self.profile.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

fn profile_dir() -> Result<PathBuf, Error> {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    let dir = std::env::temp_dir().join(format!(
        "chadcn-look-{}-{}-{stamp}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    // `create` fails if the name is taken, and nobody else may read the profile.
    DirBuilder::new()
        .mode(0o700)
        .create(&dir)
        .map_err(Error::Start)?;
    Ok(dir)
}

impl Page {
    /// Starts `browser` headless and opens one empty page.
    ///
    /// # Errors
    /// If it cannot be started or does not answer.
    pub fn open(browser: &Path) -> Result<Self, Error> {
        let profile = profile_dir()?;
        let log = File::create(profile.join("browser.log")).map_err(Error::Start)?;
        let mut user_data = std::ffi::OsString::from("--user-data-dir=");
        user_data.push(profile.join("profile"));
        // The protocol pipe is file descriptors 3 and 4, which only a shell can set up
        // without unsafe code.
        let mut child = Command::new("sh")
            .args(["-c", r#"exec "$0" "$@" 3<&0 4>&1 </dev/null >/dev/null"#])
            .arg(browser)
            .args([
                "--headless=new",
                "--remote-debugging-pipe",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-gpu",
                "--disable-extensions",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-sync",
                "--disable-dev-shm-usage",
                "--password-store=basic",
                "--use-mock-keychain",
                "--force-color-profile=srgb",
                // Coloured text edges follow the machine's font settings; grey ones are the same anywhere.
                "--disable-lcd-text",
                // Redrawing a part of what is there leaves other edge pixels than drawing it whole.
                "--disable-partial-raster",
                "--mute-audio",
                "--hide-scrollbars",
            ])
            .arg(user_data)
            .arg("about:blank")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()
            .map_err(Error::Start)?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            unreachable!("both were asked to be piped");
        };
        let (send, messages) = mpsc::channel();
        std::thread::spawn(move || {
            for message in BufReader::new(output).split(0) {
                let Ok(Ok(value)) = message.map(|bytes| serde_json::from_slice(&bytes)) else {
                    break;
                };
                if send.send(value).is_err() {
                    break;
                }
            }
        });
        let mut page = Self {
            child,
            input,
            messages,
            events: VecDeque::new(),
            session: None,
            last_id: 0,
            profile,
        };
        let target = page.call("Target.createTarget", &json!({ "url": "about:blank" }))?;
        let attached = page.call(
            "Target.attachToTarget",
            &json!({ "targetId": target["targetId"], "flatten": true }),
        )?;
        page.session = attached["sessionId"].as_str().map(str::to_owned);
        for domain in ["Page.enable", "Runtime.enable", "Log.enable"] {
            page.call(domain, &json!({}))?;
        }
        // Without it, a page loaded after `Tab` has left the last one gets no focus events.
        page.call(
            "Emulation.setFocusEmulationEnabled",
            &json!({ "enabled": true }),
        )?;
        Ok(page)
    }

    fn receive(&mut self, deadline: Instant) -> Result<Value, Error> {
        let left = deadline.saturating_duration_since(Instant::now());
        self.messages.recv_timeout(left).map_err(|_| {
            let log = std::fs::read_to_string(self.profile.join("browser.log")).unwrap_or_default();
            let tail: Vec<&str> = log.lines().rev().take(5).collect();
            Error::Silent(tail.into_iter().rev().collect::<Vec<_>>().join("\n"))
        })
    }

    /// Sends one protocol command and waits for its answer.
    ///
    /// # Errors
    /// If the browser refuses it or does not answer in time.
    pub fn call(&mut self, method: &str, params: &Value) -> Result<Value, Error> {
        self.last_id += 1;
        let id = self.last_id;
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = &self.session {
            message["sessionId"] = session.as_str().into();
        }
        let mut bytes = message.to_string().into_bytes();
        bytes.push(0);
        self.input.write_all(&bytes).map_err(Error::Start)?;
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let mut answer = self.receive(deadline)?;
            if answer["id"].as_u64() == Some(id) {
                return match answer.get("error") {
                    Some(error) => Err(Error::Protocol {
                        method: method.to_owned(),
                        message: error["message"].as_str().unwrap_or("unknown").to_owned(),
                    }),
                    None => Ok(answer["result"].take()),
                };
            }
            if answer.get("method").is_some() {
                self.events.push_back(answer);
            }
        }
    }

    /// The value of a JavaScript expression; a promise is awaited.
    ///
    /// # Errors
    /// If it throws.
    pub fn eval(&mut self, expression: &str) -> Result<Value, Error> {
        let mut answer = self.call(
            "Runtime.evaluate",
            &json!({ "expression": expression, "returnByValue": true, "awaitPromise": true }),
        )?;
        if let Some(thrown) = answer.get("exceptionDetails") {
            return Err(Error::Script(
                thrown["exception"]["description"]
                    .as_str()
                    .unwrap_or("unknown exception")
                    .to_owned(),
            ));
        }
        Ok(answer["result"]["value"].take())
    }

    /// Sets the size of the window in CSS pixels, and the colour scheme. Below 600 wide it
    /// behaves as a phone: touch, and the page's viewport tag decides the layout.
    ///
    /// # Errors
    /// If the browser refuses.
    pub fn viewport(&mut self, width: u32, height: u32, scheme: Option<&str>) -> Result<(), Error> {
        let phone = width < 600;
        self.call(
            "Emulation.setDeviceMetricsOverride",
            &json!({ "width": width, "height": height, "deviceScaleFactor": 1, "mobile": phone }),
        )?;
        self.call(
            "Emulation.setTouchEmulationEnabled",
            &json!({ "enabled": phone }),
        )?;
        let features = match scheme {
            Some(scheme) => json!([{ "name": "prefers-color-scheme", "value": scheme }]),
            None => json!([]),
        };
        self.call(
            "Emulation.setEmulatedMedia",
            &json!({ "features": features }),
        )?;
        Ok(())
    }

    /// Sets a cookie for the host of `url` and no other, hidden from the page's scripts so
    /// that nothing a report quotes can hold it.
    ///
    /// # Errors
    /// If `url` is not http or https, or the browser will not keep the cookie. Neither
    /// message has the value.
    pub fn set_cookie(&mut self, url: &str, cookie: &Cookie) -> Result<(), Error> {
        let secure = url.starts_with("https://");
        if !secure && !url.starts_with("http://") {
            return Err(Error::Cookie(
                "only a page at an http or https address can have one".to_owned(),
            ));
        }
        // No `domain`: that is what keeps it from subdomains.
        let answer = self.call(
            "Network.setCookie",
            &json!({
                "name": cookie.name,
                "value": cookie.value,
                "url": url,
                "path": "/",
                "secure": secure,
                "httpOnly": true,
            }),
        )?;
        if answer["success"] == false {
            return Err(Error::Cookie(format!(
                "the browser will not keep `{}`",
                cookie.name
            )));
        }
        Ok(())
    }

    /// Loads `url` and waits until it has loaded, fonts included, and been painted.
    ///
    /// # Errors
    /// If it cannot be loaded.
    pub fn goto(&mut self, url: &str) -> Result<(), Error> {
        self.events.clear();
        let answer = self.call("Page.navigate", &json!({ "url": url }))?;
        if let Some(reason) = answer["errorText"].as_str() {
            return Err(Error::Load {
                url: url.to_owned(),
                reason: reason.to_owned(),
            });
        }
        let deadline = Instant::now() + TIMEOUT;
        let mut seen = 0;
        loop {
            if self
                .events
                .iter()
                .skip(seen)
                .any(|e| e["method"] == "Page.loadEventFired")
            {
                break;
            }
            seen = self.events.len();
            let message = self.receive(deadline)?;
            if message.get("method").is_some() {
                self.events.push_back(message);
            }
        }
        self.settle()
    }

    /// Waits for fonts, two frames and the animations that end, so that what is measured
    /// is what stays. An animation still running after two seconds is left to run, and one that
    /// follows scrolling is not waited for: it never ends.
    ///
    /// # Errors
    /// If the page does not answer.
    pub fn settle(&mut self) -> Result<(), Error> {
        self.eval(
            "document.fonts.ready.then(() => new Promise((done) => \
             requestAnimationFrame(() => requestAnimationFrame(() => done())))).then(() => \
             Promise.race([Promise.allSettled(document.getAnimations()\
             .filter((a) => a.timeline === document.timeline && a.effect?.getComputedTiming().endTime !== Infinity)\
             .map((a) => a.finished)), new Promise((done) => setTimeout(done, 2000))]))",
        )?;
        Ok(())
    }

    /// Errors the page wrote or threw since it was loaded.
    #[must_use]
    pub fn console_errors(&self) -> Vec<String> {
        let mut errors = Vec::new();
        for event in &self.events {
            let params = &event["params"];
            let text = match event["method"].as_str() {
                Some("Runtime.exceptionThrown") => {
                    let details = &params["exceptionDetails"];
                    details["exception"]["description"]
                        .as_str()
                        .or_else(|| details["text"].as_str())
                        .map(str::to_owned)
                }
                Some("Runtime.consoleAPICalled") if params["type"] == "error" => Some(
                    params["args"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|a| {
                            a["value"]
                                .as_str()
                                .map(str::to_owned)
                                .or_else(|| a["description"].as_str().map(str::to_owned))
                        })
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
                Some("Log.entryAdded") if params["entry"]["level"] == "error" => {
                    let entry = &params["entry"];
                    let url = entry["url"].as_str().unwrap_or_default();
                    // Browsers ask for it unprompted.
                    (!url.ends_with("/favicon.ico"))
                        .then(|| format!("{} {url}", entry["text"].as_str().unwrap_or_default()))
                }
                _ => None,
            };
            if let Some(text) = text {
                errors.push(text.lines().next().unwrap_or_default().trim().to_owned());
            }
        }
        errors
    }

    /// Moves the pointer to a point of the window.
    ///
    /// # Errors
    /// If the browser refuses.
    pub fn hover(&mut self, x: f64, y: f64) -> Result<(), Error> {
        self.call(
            "Input.dispatchMouseEvent",
            &json!({ "type": "mouseMoved", "x": x, "y": y }),
        )?;
        Ok(())
    }

    /// Presses and releases a key that types no text, such as `Tab` or `Escape`.
    ///
    /// # Errors
    /// If the browser refuses.
    pub fn press(&mut self, key: Key) -> Result<(), Error> {
        let (name, code) = key.parts();
        let mut event = json!({ "key": name, "code": name, "windowsVirtualKeyCode": code });
        // Without the carriage return nothing is activated.
        if key == Key::Enter {
            event["type"] = "keyDown".into();
            event["text"] = "\r".into();
        } else {
            event["type"] = "rawKeyDown".into();
        }
        self.call("Input.dispatchKeyEvent", &event)?;
        event["type"] = "keyUp".into();
        self.call("Input.dispatchKeyEvent", &event)?;
        Ok(())
    }

    /// A PNG of the area `width` by `height` from the top left of the document.
    ///
    /// # Errors
    /// If the browser refuses or answers something that is not base64.
    pub fn screenshot(&mut self, width: u32, height: u32) -> Result<Vec<u8>, Error> {
        let answer = self.call(
            "Page.captureScreenshot",
            &json!({
                "format": "png",
                "captureBeyondViewport": true,
                "clip": { "x": 0, "y": 0, "width": width, "height": height, "scale": 1 },
            }),
        )?;
        answer["data"]
            .as_str()
            .and_then(base64::decode)
            .ok_or_else(|| Error::Protocol {
                method: "Page.captureScreenshot".to_owned(),
                message: "no image".to_owned(),
            })
    }
}

/// A key [`Page::press`] knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Key {
    /// Moves the focus on.
    Tab,
    /// Activates, or confirms a choice.
    Enter,
    /// Closes what is open.
    Escape,
    /// The next choice.
    ArrowDown,
}

impl Key {
    const fn parts(self) -> (&'static str, u8) {
        match self {
            Self::Tab => ("Tab", 9),
            Self::Enter => ("Enter", 13),
            Self::Escape => ("Escape", 27),
            Self::ArrowDown => ("ArrowDown", 40),
        }
    }
}
