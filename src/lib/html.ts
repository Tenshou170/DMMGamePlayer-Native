import DOMPurify from "dompurify";

const allowedTags = [
  "a",
  "abbr",
  "b",
  "blockquote",
  "br",
  "caption",
  "code",
  "dd",
  "div",
  "dl",
  "dt",
  "em",
  "font",
  "h1",
  "h2",
  "h3",
  "h4",
  "h5",
  "h6",
  "hr",
  "i",
  "img",
  "li",
  "ol",
  "p",
  "pre",
  "s",
  "small",
  "span",
  "strong",
  "sub",
  "sup",
  "table",
  "tbody",
  "td",
  "th",
  "thead",
  "tr",
  "u",
  "ul",
];
const allowedAttributes = [
  "align",
  "alt",
  "border",
  "cellpadding",
  "cellspacing",
  "class",
  "colspan",
  "color",
  "height",
  "href",
  "rowspan",
  "src",
  "style",
  "title",
  "valign",
  "width",
];

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

/**
 * DMM ships a few bodies as HTML: game descriptions (`content_text`), mission copy and the EULA
 * block. They are rendered with `{@html}`, so only explicitly allowed formatting is retained.
 */
export function sanitizeHtml(html: string): string {
  if (typeof window === "undefined") return escapeHtml(html);

  return DOMPurify.sanitize(html, {
    ALLOWED_TAGS: allowedTags,
    ALLOWED_ATTR: allowedAttributes,
    ALLOW_DATA_ATTR: false,
  });
}

/**
 * Formats DMM store summary comments (`item.comment`), which mix literal `<br>` line
 * breaks with `{color=...}...{/color}` pseudo-BBCode tags.
 */
export function formatDmmComment(text: string): string {
  const escaped = text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/&lt;br\s*\/?&gt;/gi, "<br />")
    .replace(/\r?\n/g, "<br />")
    .replace(/\{color=([a-zA-Z]+|#[0-9a-fA-F]{3,6})\}/g, (_m, c: string) => {
      const safe = c.toLowerCase() === "red" ? "#ef4444" : c;
      return `<span style="color: ${safe}; font-weight: 600;">`;
    })
    .replace(/\{\/color\}/g, "</span>");
  return sanitizeHtml(escaped);
}
