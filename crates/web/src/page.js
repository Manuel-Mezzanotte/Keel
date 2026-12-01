// Keel's script in the page of the project, put there before the page's
// own: the console and the errors go to Keel, and "Pick an element" lets a
// click choose a piece of the page, whose selector, HTML and CSS go to
// Claude. It posts JSON to Keel's handler, `keel`.
(() => {
  if (window.__keel) return;
  const post = (message) => {
    try {
      window.webkit.messageHandlers.keel.postMessage(JSON.stringify(message));
    } catch (error) {}
  };

  // ---------------------------------------------------------------- console
  // An error with its message: WebKit's stack does not say it.
  const errorText = (error) => {
    const head = String(error);
    const stack = error && error.stack ? String(error.stack) : "";
    return stack.includes(head) ? stack : head + (stack ? "\n" + stack : "");
  };
  const shown = (value) => {
    try {
      if (typeof value === "string") return value;
      if (value instanceof Error) return errorText(value);
      if (value instanceof Element) return "<" + value.tagName.toLowerCase() + ">";
      const text = JSON.stringify(value);
      return text === undefined ? String(value) : text;
    } catch (error) {
      return String(value);
    }
  };
  for (const level of ["log", "info", "warn", "error", "debug"]) {
    const original = console[level];
    console[level] = function (...values) {
      post({ kind: "console", level, text: values.map(shown).join(" ").slice(0, 4000) });
      return original.apply(this, values);
    };
  }
  window.addEventListener("error", (event) => {
    const where = event.filename ? event.filename + ":" + event.lineno + ":" + event.colno : "";
    post({
      kind: "console",
      level: "error",
      text: (event.error ? errorText(event.error) : event.message || "Error").slice(0, 4000),
      source: where,
    });
  });
  window.addEventListener("unhandledrejection", (event) => {
    post({ kind: "console", level: "error", text: ("Unhandled rejection: " + shown(event.reason)).slice(0, 4000) });
  });

  // ----------------------------------------------------- picking an element
  // A selector that finds the element alone: its id, or the way down to it
  // from the nearest ancestor with one.
  const selector = (element) => {
    const parts = [];
    let node = element;
    while (node && node.nodeType === 1 && node !== document.documentElement) {
      if (node.id && document.querySelectorAll("#" + CSS.escape(node.id)).length === 1) {
        parts.unshift("#" + CSS.escape(node.id));
        break;
      }
      let part = node.tagName.toLowerCase();
      const classes = [...node.classList].filter((name) => !name.startsWith("keel-")).slice(0, 2);
      if (classes.length) part += "." + classes.map((name) => CSS.escape(name)).join(".");
      const parent = node.parentElement;
      if (parent) {
        const alike = [...parent.children].filter((child) => child.tagName === node.tagName);
        if (alike.length > 1) part += ":nth-of-type(" + (alike.indexOf(node) + 1) + ")";
      }
      parts.unshift(part);
      node = parent;
    }
    return parts.join(" > ");
  };
  // The CSS the element really has, the properties that say something.
  const properties = [
    "display", "position", "top", "right", "bottom", "left", "width", "height",
    "margin", "padding", "border", "border-radius", "box-shadow", "color",
    "background-color", "background-image", "font-family", "font-size",
    "font-weight", "line-height", "text-align", "flex-direction", "flex-wrap",
    "justify-content", "align-items", "gap", "grid-template-columns", "z-index",
    "opacity", "overflow", "transform",
  ];
  const empty = new Set(["none", "normal", "auto", "0px", "rgba(0, 0, 0, 0)", "static", "visible", "0px none rgb(0, 0, 0)"]);
  const styles = (element) => {
    const computed = getComputedStyle(element);
    const lines = [];
    for (const property of properties) {
      const value = computed.getPropertyValue(property);
      if (!value || empty.has(value)) continue;
      if (property === "opacity" && value === "1") continue;
      if (["top", "right", "bottom", "left", "z-index"].includes(property) && computed.position === "static") continue;
      // What only a flex or a grid box uses, only there.
      const flex = computed.display.includes("flex");
      const grid = computed.display.includes("grid");
      if (["flex-direction", "flex-wrap"].includes(property) && !flex) continue;
      if (["justify-content", "align-items", "gap"].includes(property) && !flex && !grid) continue;
      if (property === "grid-template-columns" && !grid) continue;
      if (property === "font-weight" && value === "400") continue;
      lines.push(property + ": " + value + ";");
    }
    return lines.join("\n");
  };
  let picking = false;
  let box = null;
  const place = (element) => {
    const rect = element.getBoundingClientRect();
    Object.assign(box.style, {
      left: rect.left + "px",
      top: rect.top + "px",
      width: rect.width + "px",
      height: rect.height + "px",
      display: "block",
    });
  };
  const over = (event) => {
    if (event.target !== box) place(event.target);
  };
  const swallow = (event) => {
    event.preventDefault();
    event.stopPropagation();
  };
  const click = (event) => {
    swallow(event);
    const element = event.target;
    const rect = element.getBoundingClientRect();
    post({
      kind: "pick",
      selector: selector(element),
      html: element.outerHTML.slice(0, 3000),
      css: styles(element),
      rect: [rect.left, rect.top, rect.width, rect.height],
      more: event.shiftKey,
    });
    // With Shift, more of them.
    if (!event.shiftKey) stop(true);
  };
  const key = (event) => {
    if (event.key === "Escape") {
      swallow(event);
      stop(true);
    }
  };
  const start = () => {
    if (picking) return;
    picking = true;
    box = document.createElement("div");
    box.className = "keel-pick";
    box.style.cssText =
      "position:fixed;pointer-events:none;z-index:2147483647;display:none;" +
      "border:2px solid #d97757;background:rgba(217,119,87,.14);border-radius:3px;box-sizing:border-box";
    document.documentElement.appendChild(box);
    document.addEventListener("mouseover", over, true);
    document.addEventListener("click", click, true);
    document.addEventListener("mousedown", swallow, true);
    document.addEventListener("mouseup", swallow, true);
    document.addEventListener("keydown", key, true);
    document.documentElement.style.cursor = "crosshair";
  };
  const stop = (tell) => {
    if (!picking) return;
    picking = false;
    document.removeEventListener("mouseover", over, true);
    document.removeEventListener("click", click, true);
    document.removeEventListener("mousedown", swallow, true);
    document.removeEventListener("mouseup", swallow, true);
    document.removeEventListener("keydown", key, true);
    document.documentElement.style.cursor = "";
    if (box) box.remove();
    box = null;
    if (tell) post({ kind: "pick-end" });
  };
  // ⌘⇧S in the page: picking starts here, and Keel knows.
  document.addEventListener(
    "keydown",
    (event) => {
      if (event.metaKey && event.shiftKey && (event.key === "s" || event.key === "S")) {
        swallow(event);
        if (!picking) {
          start();
          post({ kind: "pick-start" });
        }
      }
    },
    true,
  );
  window.__keel = { pick: (on) => (on ? start() : stop(false)) };
})();
