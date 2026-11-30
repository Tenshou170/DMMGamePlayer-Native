import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";

const outputDir = path.resolve("build");
const htmlPath = path.join(outputDir, "index.html");
let html = await readFile(htmlPath, "utf8");
const scripts = [];

html = html.replace(/<script\b([^>]*)>([\s\S]*?)<\/script\s*>/gi, (script, attributes, source) => {
  if (/\bsrc\s*=/i.test(attributes) || !source.trim()) return script;

  const digest = createHash("sha256").update(source).digest("hex").slice(0, 16);
  const filename = `inline-${digest}.js`;
  scripts.push(writeFile(path.join(outputDir, filename), source));
  return `<script${attributes} src="/${filename}"></script>`;
});

if (/<script\b(?![^>]*\bsrc\s*=)[^>]*>[\s\S]*?<\/script\s*>/i.test(html)) {
  throw new Error("Could not externalize all inline scripts from the static app shell");
}

await Promise.all(scripts);
await writeFile(htmlPath, html);
