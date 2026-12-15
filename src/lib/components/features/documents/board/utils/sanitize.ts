const ALLOWED_TAGS = new Set([
  "B",
  "STRONG",
  "I",
  "EM",
  "U",
  "S",
  "STRIKE",
  "BR",
  "DIV",
  "P",
  "SPAN",
  "UL",
  "OL",
  "LI",
  "SUB",
  "SUP",
]);

const ALLOWED_STYLE_PROPS = new Set([
  "font-size",
  "text-align",
  "font-weight",
  "font-style",
  "text-decoration",
  "text-decoration-line",
  "white-space",
]);

const SAFE_FONT_SIZE = /^\d{1,3}(\.\d+)?(pt|px|em|rem|%)$/;
const SAFE_TEXT_ALIGN = /^(left|right|center|justify|start|end)$/;

function sanitizeStyle(styleValue: string): string {
  const safe: string[] = [];
  for (const chunk of styleValue.split(";")) {
    const [rawProp, ...rawValueParts] = chunk.split(":");
    if (!rawProp || rawValueParts.length === 0) continue;
    const prop = rawProp.trim().toLowerCase();
    const value = rawValueParts.join(":").trim();
    if (!ALLOWED_STYLE_PROPS.has(prop) || !value) continue;

    if (prop === "font-size" && !SAFE_FONT_SIZE.test(value)) continue;
    if (prop === "text-align" && !SAFE_TEXT_ALIGN.test(value.toLowerCase())) continue;
    if (/(url\(|expression\(|@import|javascript:)/i.test(value)) continue;

    safe.push(`${prop}: ${value}`);
  }
  return safe.join("; ");
}

function sanitizeNode(node: Node, doc: Document): Node | null {
  if (node.nodeType === Node.TEXT_NODE) {
    return doc.createTextNode(node.textContent ?? "");
  }

  if (node.nodeType !== Node.ELEMENT_NODE) {
    return null;
  }

  const el = node as HTMLElement;
  const tag = el.tagName.toUpperCase();

  if (!ALLOWED_TAGS.has(tag)) {
    const fragment = doc.createDocumentFragment();
    for (const child of Array.from(el.childNodes)) {
      const sanitizedChild = sanitizeNode(child, doc);
      if (sanitizedChild) fragment.appendChild(sanitizedChild);
    }
    return fragment;
  }

  const clean = doc.createElement(tag.toLowerCase());

  if (tag === "SPAN" || tag === "DIV" || tag === "P") {
    const style = el.getAttribute("style");
    if (style) {
      const sanitizedStyle = sanitizeStyle(style);
      if (sanitizedStyle) clean.setAttribute("style", sanitizedStyle);
    }
  }

  for (const child of Array.from(el.childNodes)) {
    const sanitizedChild = sanitizeNode(child, doc);
    if (sanitizedChild) clean.appendChild(sanitizedChild);
  }

  return clean;
}

export function sanitizeDocumentHtml(html: string): string {
  if (!html) return "";
  if (typeof window === "undefined" || typeof DOMParser === "undefined") {
    return "";
  }

  const parser = new DOMParser();
  const parsed = parser.parseFromString(`<div>${html}</div>`, "text/html");
  const source = parsed.body.firstElementChild;
  if (!source) return "";

  const out = parsed.createElement("div");
  for (const child of Array.from(source.childNodes)) {
    const sanitizedChild = sanitizeNode(child, parsed);
    if (sanitizedChild) out.appendChild(sanitizedChild);
  }

  return out.innerHTML;
}
