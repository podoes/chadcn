// Installed once per page as `window.__look`; it reads the page and changes nothing.
(() => {
  const CONTROLS = "a[href], button, input:not([type=hidden]), select, textarea, summary, " +
    "[tabindex]:not([tabindex='-1']), [role=button], [role=tab], [role=menuitem], " +
    "[role=switch], [role=checkbox], [role=radio], [role=link]";
  const MIN_TARGET = 24;
  const round = Math.round;

  const selector = (element) => {
    if (element.id && document.querySelectorAll(`#${CSS.escape(element.id)}`).length === 1) {
      return `#${CSS.escape(element.id)}`;
    }
    const parts = [];
    for (let at = element; at && at !== document.documentElement; at = at.parentElement) {
      if (at.id && parts.length) {
        parts.unshift(`#${CSS.escape(at.id)}`);
        break;
      }
      let part = at.localName;
      const own = [...at.classList].find((c) => !c.startsWith("cn-")) ?? at.classList[0];
      if (own) part += `.${CSS.escape(own)}`;
      const twins = at.parentElement
        ? [...at.parentElement.children].filter((c) => c.localName === at.localName)
        : [];
      if (twins.length > 1) part += `:nth-of-type(${twins.indexOf(at) + 1})`;
      parts.unshift(part);
      if (document.querySelectorAll(parts.join(" > ")).length === 1) break;
    }
    return parts.join(" > ");
  };

  const component = (element) => element.closest("[data-ui]")?.dataset.ui ?? null;

  const where = (element) => ({ selector: selector(element), component: component(element) });

  const hiddenForSight = (element) => {
    for (let at = element; at; at = at.parentElement) {
      const style = getComputedStyle(at);
      if (style.clipPath === "inset(50%)") return true;
      const box = at.getBoundingClientRect();
      if (style.overflow === "hidden" && box.width <= 1 && box.height <= 1) return true;
    }
    return false;
  };

  const visible = (element) => {
    if (!element.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return false;
    const box = element.getBoundingClientRect();
    return box.width > 1 && box.height > 1 && !hiddenForSight(element);
  };

  // What a modal dialog covers cannot be used or read.
  const covered = (element) => {
    const modal = document.querySelector("dialog:modal");
    return Boolean(element.closest("[inert]") || (modal && !modal.contains(element)));
  };

  const textNodes = () => {
    const nodes = [];
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) {
      const node = walker.currentNode;
      const parent = node.parentElement;
      if (!node.data.trim() || !parent || parent.closest("script, style, noscript, option")) continue;
      if (visible(parent) && !covered(parent)) nodes.push(node);
    }
    return nodes;
  };

  const rects = (node) => {
    const range = document.createRange();
    range.selectNodeContents(node);
    return [...range.getClientRects()].filter((r) => r.width > 0 && r.height > 0);
  };

  const quote = (text) => {
    const flat = text.trim().replace(/\s+/g, " ");
    return `"${flat.length > 40 ? `${flat.slice(0, 39)}…` : flat}"`;
  };

  const overflow = (width, texts, report) => {
    const root = document.documentElement;
    const extent = root.scrollWidth - width;
    if (width < 600 && !document.querySelector("meta[name=viewport]")) {
      report("no-viewport", root, `no viewport tag, so a phone lays the page out about 980px wide, not ${width}px`,
        'add <meta name="viewport" content="width=device-width, initial-scale=1"> to <head>');
    }
    if (extent <= 1) return;
    const contained = (element) => {
      for (let at = element.parentElement; at && at !== document.body && at !== root; at = at.parentElement) {
        if (getComputedStyle(at).overflowX !== "visible") return true;
      }
      return false;
    };
    const offenders = new Map();
    for (const element of document.body.querySelectorAll("*")) {
      const box = element.getBoundingClientRect();
      if (box.right + scrollX > width + 1 && visible(element) && !contained(element)) {
        offenders.set(element, box);
      }
    }
    for (const node of texts) {
      const parent = node.parentElement;
      const wide = rects(node).find((r) => r.right + scrollX > width + 1);
      if (wide && !contained(parent) && getComputedStyle(parent).overflowX === "visible") {
        offenders.set(parent, wide);
      }
    }
    const outermost = [...offenders].filter(([element]) => {
      for (let at = element.parentElement; at; at = at.parentElement) {
        if (offenders.has(at)) return false;
      }
      return true;
    });
    for (const [element, box] of outermost.slice(0, 5)) {
      report("horizontal-overflow", element,
        `ends at x=${round(box.right + scrollX)} in a ${width}px window (${round(box.width)}px wide), so the page scrolls sideways by ${extent}px`,
        "let it shrink or wrap: min-width: 0 on flex and grid children, flex-wrap: wrap, max-width: 100%, or its own overflow-x: auto");
    }
    if (!outermost.length) {
      report("horizontal-overflow", root, `the page is ${root.scrollWidth}px wide in a ${width}px window`,
        "find the box wider than the window and let it shrink");
    }
  };

  const layer = (element) => element.closest("dialog[open], :popover-open");

  // Whether `area` stays out of where a text control shows its text, as a button placed
  // in the control's padding does.
  const inPadding = (field, area) => {
    if (!field.matches("input, textarea, select")) return false;
    const box = field.getBoundingClientRect();
    const style = getComputedStyle(field);
    const left = box.left + parseFloat(style.paddingLeft);
    const right = box.right - parseFloat(style.paddingRight);
    return area.left >= right - 1 || area.right <= left + 1;
  };

  // The part of an element that the boxes around it do not cut off or scroll away.
  const shownBox = (element) => {
    let { left, right, top, bottom } = element.getBoundingClientRect();
    const end = layer(element)?.parentElement ?? document.body;
    for (let at = element.parentElement; at && at !== end; at = at.parentElement) {
      const { overflowX, overflowY } = getComputedStyle(at);
      const box = at.getBoundingClientRect();
      if (overflowX !== "visible") [left, right] = [Math.max(left, box.left), Math.min(right, box.right)];
      if (overflowY !== "visible") [top, bottom] = [Math.max(top, box.top), Math.min(bottom, box.bottom)];
    }
    return { left, right, top, bottom };
  };

  const overlap = (controls, report) => {
    const boxes = new Map(controls.map((control) => [control, shownBox(control)]));
    for (let i = 0; i < controls.length; i += 1) {
      const a = controls[i];
      const first = boxes.get(a);
      for (const b of controls.slice(i + 1)) {
        if (a.contains(b) || b.contains(a) || layer(a) !== layer(b)) continue;
        const second = boxes.get(b);
        const area = {
          left: Math.max(first.left, second.left),
          right: Math.min(first.right, second.right),
          top: Math.max(first.top, second.top),
          bottom: Math.min(first.bottom, second.bottom),
        };
        const width = area.right - area.left;
        const height = area.bottom - area.top;
        if (width <= 1 || height <= 1 || inPadding(a, area) || inPadding(b, area)) continue;
        report("overlap", b, `covers ${round(width)}×${round(height)}px of ${selector(a)}`,
          "give them their own space: a gap in the flex or grid parent, or remove the negative margin or absolute position");
      }
    }
  };

  const clipped = (texts, report) => {
    const seen = new Set();
    for (const node of texts) {
      const parent = node.parentElement;
      if (seen.has(parent)) continue;
      const boxes = rects(node);
      for (let at = parent; at && at !== document.documentElement; at = at.parentElement) {
        const style = getComputedStyle(at);
        const scrolls = (v) => v === "auto" || v === "scroll";
        if (scrolls(style.overflowX) || scrolls(style.overflowY)) break;
        const control = at.matches("button, a[href], summary, [role=button], [role=tab]") &&
          style.display !== "inline";
        const cutsX = style.overflowX !== "visible";
        const cutsY = style.overflowY !== "visible";
        if (!cutsX && !cutsY && !control) continue;
        const frame = at.getBoundingClientRect();
        const x = Math.max(0, ...boxes.map((r) => Math.max(r.right - frame.right, frame.left - r.left)));
        const y = Math.max(0, ...boxes.map((r) => Math.max(r.bottom - frame.bottom, frame.top - r.top)));
        const lostX = (cutsX || control) && x > 1.5 ? x : 0;
        // Glyph boxes are a little taller than a tight line.
        const lostY = (cutsY || control) && y > 4 ? y : 0;
        if (lostX || lostY) {
          seen.add(parent);
          report("clipped-text", parent,
            `${quote(node.data)} ${cutsX || cutsY ? "is cut off" : "spills out"} by ${round(lostX || lostY)}px ${lostX ? "sideways" : "vertically"} (box ${round(frame.width)}×${round(frame.height)}px)`,
            "remove the fixed width or height, or let the text wrap (white-space: normal, min-width: 0)");
          break;
        }
      }
    }
  };

  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 1;
  const pen = canvas.getContext("2d", { willReadFrequently: true });
  // Any CSS colour, as [r, g, b, alpha from 0 to 1].
  const rgba = (colour) => {
    pen.clearRect(0, 0, 1, 1);
    pen.fillStyle = colour;
    pen.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = pen.getImageData(0, 0, 1, 1).data;
    return [r, g, b, a / 255];
  };
  const over = (top, under) => [0, 1, 2].map((i) => top[i] * top[3] + under[i] * (1 - top[3])).concat(1);
  const luminance = (colour) => {
    const [r, g, b] = colour.map((v) => {
      const c = v / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const hex = (colour) => `#${colour.slice(0, 3).map((v) => round(v).toString(16).padStart(2, "0")).join("")}`;

  // The colour behind the text of `element`, or null if a picture is there.
  const backdrop = (element) => {
    const layers = [];
    for (let at = element; at; at = at.parentElement) {
      const style = getComputedStyle(at);
      if (style.backgroundImage !== "none") return null;
      const colour = rgba(style.backgroundColor);
      if (colour[3] > 0) layers.push(colour);
      if (colour[3] === 1) break;
    }
    const probe = document.body.appendChild(document.createElement("div"));
    probe.style.color = "Canvas";
    let result = rgba(getComputedStyle(probe).color);
    probe.remove();
    for (const colour of layers.reverse()) result = over(colour, result);
    return result;
  };

  const contrast = (texts, report) => {
    const shown = new Map();
    for (const node of texts) shown.set(node.parentElement, node.data);
    for (const field of document.querySelectorAll("input:not([type=checkbox], [type=radio], [type=hidden], [type=range]), textarea")) {
      const text = field.value || field.placeholder;
      if (text && visible(field) && !covered(field)) shown.set(field, text);
    }
    for (const [element, text] of shown) {
      // WCAG exempts what is part of an inactive control, its label included.
      if (element.closest(":disabled, [aria-disabled=true], [aria-hidden=true]") ||
          element.closest("label")?.control?.disabled) continue;
      const style = getComputedStyle(element);
      const placeholder = element.matches("input, textarea") && !element.value;
      const ink = rgba(placeholder ? getComputedStyle(element, "::placeholder").color : style.color);
      for (let at = element; at; at = at.parentElement) ink[3] *= Number(getComputedStyle(at).opacity);
      const behind = backdrop(element);
      if (!behind) continue;
      const front = over(ink, behind);
      const [dark, light] = [luminance(front), luminance(behind)].sort((a, b) => a - b);
      const ratio = (light + 0.05) / (dark + 0.05);
      const size = parseFloat(style.fontSize);
      const large = size >= 24 || (size >= 18.66 && Number(style.fontWeight) >= 700);
      const needed = large ? 3 : 4.5;
      // Rounded down, so that a failure never reads as a pass.
      if (ratio < needed - 0.005) {
        report("low-contrast", element,
          `${quote(text)} is ${hex(front)} on ${hex(behind)}: ${(Math.floor(ratio * 100) / 100).toFixed(2)}:1, and ${size}px text needs ${needed}:1`,
          "use --cn-ink or --cn-ink-muted on a surface token, or an on-* token on its fill");
      }
    }
  };

  const targets = (controls, report) => {
    for (const element of controls) {
      const parent = element.parentElement;
      const inline = element.matches("a[href]") && getComputedStyle(element).display === "inline" &&
        [...parent.childNodes].some((n) => n.nodeType === 3 && n.data.trim());
      if (inline) continue;
      const boxes = [element, ...(element.labels ?? [])].filter(visible).map((e) => e.getBoundingClientRect());
      const width = Math.max(...boxes.map((r) => r.right)) - Math.min(...boxes.map((r) => r.left));
      const height = Math.max(...boxes.map((r) => r.bottom)) - Math.min(...boxes.map((r) => r.top));
      if (width < MIN_TARGET - 0.5 || height < MIN_TARGET - 0.5) {
        report("tiny-target", element,
          `${round(width)}×${round(height)}px; a finger needs at least ${MIN_TARGET}×${MIN_TARGET}px (44×44 is comfortable)`,
          "add padding or min-height and min-width, or wrap it in its label");
      }
    }
  };

  const audit = (width) => {
    const findings = [];
    const report = (rule, element, problem, fix) => findings.push({ rule, ...where(element), problem, fix });
    const texts = textNodes();
    const controls = [...document.querySelectorAll(CONTROLS)].filter(
      (e) => visible(e) && !covered(e) && !e.matches(":disabled"));
    overflow(width, texts, report);
    overlap(controls, report);
    clipped(texts, report);
    contrast(texts, report);
    targets(controls, report);
    return findings;
  };

  const visited = new Set();
  let previous = null;
  const label = (element) => {
    const text = element.getAttribute("aria-label") || element.labels?.[0]?.textContent ||
      element.textContent || element.title || element.getAttribute("placeholder") || "";
    const kind = element.getAttribute("role") ??
      (element.localName === "input" ? `${element.type} input` : element.localName === "a" ? "link" : element.localName);
    return text.trim() ? `${kind} ${quote(text)}` : kind;
  };
  // Where `element` is for someone who comes from or goes to `other`. Both are measured at
  // the same time, as the focus scrolls; what is in a scrolling box is where the box is.
  const place = (element, other) => {
    let shown = element;
    for (let at = element.parentElement; at && !at.contains(other); at = at.parentElement) {
      if (/auto|scroll/.test(getComputedStyle(at).overflow)) shown = at;
    }
    return shown.getBoundingClientRect();
  };
  // What has the focus now: "out" between the end and the start of the page, or null once
  // the order has come round.
  const focused = () => {
    const element = document.activeElement;
    if (!element || element === document.body) return "out";
    if (visited.has(element)) return null;
    visited.add(element);
    let problem = null;
    if (element.tabIndex > 0) {
      problem = `tabindex="${element.tabIndex}" moves it ahead of the order of the page`;
    } else if (previous && previous.compareDocumentPosition(element) & Node.DOCUMENT_POSITION_FOLLOWING) {
      const at = place(element, previous);
      const before = place(previous, element);
      const above = at.bottom <= before.top + 1 && at.left < before.right;
      const sameRow = Math.min(at.bottom, before.bottom) - Math.max(at.top, before.top) >
        Math.min(at.height, before.height) / 2;
      if (above || (sameRow && at.right <= before.left + 1)) {
        problem = `focus goes back ${above ? "up" : "left"} from ${selector(previous)}: the order on screen is not the order in the source`;
      }
    }
    previous = element;
    return { name: label(element), ...where(element), problem };
  };

  window.__look = { audit, focused, where };
})();
