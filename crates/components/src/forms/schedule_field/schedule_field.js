// The controls of a schedule. The cron input keeps the value; these read it and set it.
(() => {
  const ROOT = '[data-ui="schedule-field"]';
  const cron = (root) => root.querySelector(".cn-sched-cron");
  const control = (root, name) => root.querySelector(`[data-cn-sched="${name}"]`);
  const days = (root) => [...root.querySelectorAll('[data-cn-sched="day"]')];
  const has = (select, value) => [...select.options].some((option) => option.value === value);
  const number = (text, most) => /^\d{1,2}$/.test(text) && Number(text) <= most;

  // "1-5" and "1,3" as days, with Sunday as 0; nothing when it is more than that.
  const week = (text) => {
    const found = new Set();
    for (const part of text.split(",")) {
      const [, from, to = from] = /^([0-7])(?:-([0-7]))?$/.exec(part) ?? [];
      if (!from || to < from) return null;
      for (let day = Number(from); day <= Number(to); day += 1) found.add(String(day % 7));
    }
    return found;
  };

  // Sets the controls to what the expression says, and answers how often that is.
  const read = (root, text) => {
    if (!text.trim()) return "off";
    const [minute, hour, date, month, day, more] = text.trim().split(/\s+/);
    if (!day || more || month !== "*") return "custom";
    const step = (field) => (field === "*" ? "1" : /^\*\/(\d+)$/.exec(field)?.[1]);
    const every = date === "*" && day === "*";
    if (every && hour === "*" && has(control(root, "minutes"), step(minute))) {
      control(root, "minutes").value = step(minute);
      return "minutes";
    }
    if (!number(minute, 59)) return "custom";
    if (every && has(control(root, "hours"), step(hour))) {
      control(root, "hours").value = step(hour);
      control(root, "minute").value = Number(minute);
      return "hours";
    }
    if (!number(hour, 23)) return "custom";
    const on = date === "*" && !every && week(day);
    const monthly = day === "*" && has(control(root, "date"), date);
    if (!every && !on && !monthly) return "custom";
    control(root, "time").value = `${hour.padStart(2, "0")}:${minute.padStart(2, "0")}`;
    if (every) return "daily";
    if (monthly) {
      control(root, "date").value = date;
      return "monthly";
    }
    for (const box of days(root)) box.checked = on.has(box.value);
    return "weekly";
  };

  const write = (root, repeat) => {
    const [hour, minute] = control(root, "time").value.split(":").map(Number);
    const step = (name) => (control(root, name).value === "1" ? "*" : `*/${control(root, name).value}`);
    const on = days(root).filter((box) => box.checked).map((box) => box.value);
    return {
      off: () => "",
      minutes: () => `${step("minutes")} * * * *`,
      hours: () => `${Number(control(root, "minute").value)} ${step("hours")} * * *`,
      daily: () => `${minute} ${hour} * * *`,
      weekly: () => `${minute} ${hour} * * ${on.length === 7 ? "*" : on.join()}`,
      monthly: () => `${minute} ${hour} ${control(root, "date").value} * *`,
    }[repeat]?.();
  };

  const show = (root, repeat) => {
    control(root, "repeat").value = repeat;
    for (const part of root.querySelectorAll("[data-cn-for]")) {
      part.hidden = !part.dataset.cnFor.split(" ").includes(repeat);
      // A hidden control must not keep the form from being sent.
      for (const input of part.querySelectorAll("input, select")) input.disabled = part.hidden;
    }
    cron(root).hidden = repeat !== "custom";
    if (repeat === "weekly" && !days(root).some((box) => box.checked)) days(root)[0].checked = true;
    days(root)[0].setCustomValidity("");
  };

  const sync = (root) => {
    const { value } = cron(root);
    if (root.cnCron === value) return;
    root.cnCron = value;
    const repeat = read(root, value);
    show(root, has(control(root, "repeat"), repeat) ? repeat : "custom");
  };
  const scan = () => document.querySelectorAll(ROOT).forEach(sync);
  scan();
  new MutationObserver((changes) => {
    if (changes.some((c) => [...c.addedNodes].some((n) => n.matches?.(ROOT) || n.querySelector?.(ROOT)))) scan();
  }).observe(document.documentElement, { subtree: true, childList: true });
  // A reset, a signal and going back set the input without an event of its own.
  const later = () => setTimeout(scan);
  document.addEventListener("reset", later);
  document.addEventListener("datastar-signal-patch", later);
  addEventListener("pageshow", scan);

  document.addEventListener("input", (event) => {
    const root = event.target.closest?.(ROOT);
    if (!root) return;
    // What is typed as custom stays custom, also when the controls could say it.
    if (event.target === cron(root)) root.cnCron = event.target.value;
    if (!event.target.dataset.cnSched) return;
    const repeat = control(root, "repeat").value;
    if (event.target === control(root, "repeat")) {
      show(root, repeat);
      if (repeat === "custom") cron(root).focus();
    }
    const none = repeat === "weekly" && !days(root).some((box) => box.checked);
    days(root)[0].setCustomValidity(none ? "Pick at least one day." : "");
    const ready = [...root.querySelectorAll(".cn-sched [data-cn-sched]:enabled")].every((input) => input.validity.valid);
    const value = ready ? write(root, repeat) : undefined;
    if (value === undefined || value === cron(root).value) return;
    root.cnCron = cron(root).value = value;
    for (const type of ["input", "change"]) cron(root).dispatchEvent(new Event(type, { bubbles: true }));
  });
})();
