// Locale catalog checks.
//
// UI and backend errors use symbolic keys. The checks below keep both catalogs and their
// references in sync.
// This script keeps the two catalogs honest:
//
//   1. `ja` and `en` define exactly the same keys, with no key twice and no placeholder drift.
//   2. UI code does not look up translated copy by a raw Japanese literal.
//   3. Backend error lookups use catalog keys; Japanese literals are allowed only for explicitly
//      documented protocol and diagnostic values.
//   4. Every key is referenced by the UI or the backend, so the catalogs do not accumulate
//      leftovers from removed screens.
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";

const CATALOGS = {
  ja: "src/lib/locales/ja.ts",
  en: "src/lib/locales/en.ts",
  zh: "src/lib/locales/zh.ts",
};
const REFERENCE_LOCALE = "ja";
const UI_DIR = "src";
const UI_SKIP = Object.values(CATALOGS);
const BACKEND_DIR = "src-tauri/src";
const CJK = /[\u3040-\u30ff\u4e00-\u9fff]/;

/** Japanese literals that deliberately are not catalog keys. */
const BACKEND_TEXT_ALLOWLIST = new Set([
  // Chrono format: the suffix is part of a formatted date shown in the UI.
  "%Y/%m/%d %H:%Mまで",
  // Test fixtures.
  "Name=学園アイドルマスター",
  "学園アイドルマスター",
  "対魔忍RPGX",
  // The legacy positional `Display` for `ApiError`; the UI renders named-placeholder keys instead.
  "{} が HTTP {} を返しました",
  "{} が失敗しました (rc {})",
  "{} が失敗しました (rc {}): {}",
  "{} に接続できません: {}",
  "{} の応答を解釈できません: {}",
  // ApiError::Display is for Rust-side diagnostics; typed failures are localized by the UI.
  "ログインしていません",
  "セッションの有効期限が切れました。再ログインしてください。",
  "DMMサービスはメンテナンス中です。しばらくしてから再試行してください。",
  // Tray and native-dialog fallbacks: the frontend sends the translated labels on startup.
  "ウィンドウを表示",
  "マイゲーム",
  "ストア",
  "設定",
  "終了",
  "選択",
  "インストール先フォルダを選択",
  "ゲームをダウンロード中",
  // CLI desktop notifications: the CLI can run without the webview, so it carries its own texts.
  "ゲームを起動しました",
  "ゲームの起動に失敗しました: {detail}",
  "起動に失敗しました",
  "ゲームを起動するには、ブラウザで DMM のサインインを完了してください。",
  "サインインが必要です",
  "游戏已启动",
  "无法启动游戏：{detail}",
  "启动失败",
  "请在浏览器中完成 DMM 登录以继续启动游戏。",
  "需要登录",
]);

/** Every `  "key": ...` entry at the top level of a catalog object. */
const keysOf = (file) =>
  [...readFileSync(file, "utf8").matchAll(/^ {2}"(.+?)":/gm)].map((match) => match[1]);

/** `key -> value` pairs, so placeholders can be compared across catalogs. */
const entriesOf = (file) =>
  [...readFileSync(file, "utf8").matchAll(/^ {2}"(.+?)": "(.*)",?$/gm)].map((match) => ({
    key: match[1],
    value: match[2],
  }));

/** The `{name}` placeholders a string interpolates, ignores and duplicated included. */
const placeholders = (text) =>
  [...text.matchAll(/\{(\w+)\}/g)]
    .map((match) => match[1])
    .sort()
    .join(",");

const placeholderNames = (text) =>
  [...new Set([...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]))].sort();

/** Return the contents of a Rust function call, skipping parentheses inside quoted strings. */
function callArguments(source, openIndex) {
  let depth = 0;
  let inString = false;
  for (let index = openIndex; index < source.length; index += 1) {
    const char = source[index];
    if (inString) {
      if (char === "\\") index += 1;
      else if (char === '"') inString = false;
      continue;
    }
    if (char === '"') inString = true;
    else if (char === "(") depth += 1;
    else if (char === ")" && --depth === 0) return source.slice(openIndex + 1, index);
  }
  return null;
}

/** Every file under `dir` with one of `extensions`, recursively. */
function walk(dir, extensions) {
  const found = [];
  for (const entry of readdirSync(dir)) {
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) {
      found.push(...walk(path, extensions));
    } else if (extensions.some((extension) => entry.endsWith(extension))) {
      found.push(path);
    }
  }
  return found;
}

/**
 * String literals in a source file, skipping comments.
 *
 * Rust treats `'` as a char literal or lifetime; TypeScript/Svelte files are also scanned for
 * single-quoted and template strings, but only where a quote can start one, so an apostrophe in
 * prose does not swallow the rest of the line.
 */
function stringLiterals(source, { rust }) {
  const literals = [];
  let index = 0;
  const length = source.length;
  while (index < length) {
    const char = source[index];
    if (char === "/" && source[index + 1] === "/") {
      const end = source.indexOf("\n", index);
      index = end < 0 ? length : end + 1;
      continue;
    }
    if (char === "/" && source[index + 1] === "*") {
      const end = source.indexOf("*/", index + 2);
      index = end < 0 ? length : end + 2;
      continue;
    }
    if (char === "r" && /[#"]/.test(source[index + 1] ?? "")) {
      const raw = /^r(#*)"/.exec(source.slice(index));
      if (raw) {
        const terminator = `"${raw[1]}`;
        const start = index + raw[0].length;
        const end = source.indexOf(terminator, start);
        if (end < 0) break;
        literals.push(source.slice(start, end));
        index = end + terminator.length;
        continue;
      }
    }
    if (char === '"' || (!rust && char === "'" && canStartString(source, index))) {
      let cursor = index + 1;
      let value = "";
      while (cursor < length) {
        if (source[cursor] === "\\") {
          value += source[cursor + 1] ?? "";
          cursor += 2;
          continue;
        }
        if (source[cursor] === char) break;
        value += source[cursor];
        cursor += 1;
      }
      literals.push(value);
      index = cursor + 1;
      continue;
    }
    if (char === "'" && rust) {
      const charLiteral = /^'(?:\\.|[^'\\])'/.exec(source.slice(index));
      if (charLiteral) {
        index += charLiteral[0].length;
        continue;
      }
    }
    index += 1;
  }
  return literals;
}

/** `t('key')` is common in TS; `on` in prose (`don't`) is not the start of a string. */
function canStartString(source, index) {
  const previous = source[index - 1];
  return previous === undefined || /[\s([{,;:=!&|?+\-*/%<>~^]/.test(previous);
}

const keys = Object.fromEntries(
  Object.entries(CATALOGS).map(([locale, file]) => [locale, keysOf(file)])
);
const referenceKeys = new Set(keys[REFERENCE_LOCALE]);

const problems = [];
const japaneseCatalogKeys = keys[REFERENCE_LOCALE].filter((key) => CJK.test(key));
if (japaneseCatalogKeys.length > 0) {
  problems.push(
    `catalog: ${japaneseCatalogKeys.length} Japanese lookup key(s); use symbolic keys:\n  ${japaneseCatalogKeys.join("\n  ")}`
  );
}
for (const [locale, list] of Object.entries(keys)) {
  const duplicate = list.filter((key, index) => list.indexOf(key) !== index);
  if (duplicate.length > 0) {
    problems.push(`${locale}: duplicate keys: ${[...new Set(duplicate)].join(", ")}`);
  }
}

const missingIn = (locale, reference) =>
  keys[reference].filter((key) => !keys[locale].includes(key));

for (const locale of Object.keys(CATALOGS)) {
  if (locale === REFERENCE_LOCALE) continue;
  for (const [missingLocale, reference] of [
    [locale, REFERENCE_LOCALE],
    [REFERENCE_LOCALE, locale],
  ]) {
    const missing = missingIn(missingLocale, reference);
    if (missing.length > 0) {
      problems.push(
        `${missingLocale}: missing ${missing.length} key(s) from ${reference}: ${missing.join(", ")}`
      );
    }
  }
}

// A translated string that drops or renames a placeholder renders "{path}" to the user, which the
// type checker cannot see because the catalog is a plain string map.
const referenceMap = new Map(
  entriesOf(CATALOGS[REFERENCE_LOCALE]).map(({ key, value }) => [key, value])
);
for (const locale of Object.keys(CATALOGS)) {
  if (locale === REFERENCE_LOCALE) continue;
  const catalogMap = new Map(entriesOf(CATALOGS[locale]).map(({ key, value }) => [key, value]));
  for (const [key, referenceValue] of referenceMap) {
    const translated = catalogMap.get(key);
    if (translated === undefined) continue;
    const expected = placeholders(referenceValue);
    const actual = placeholders(translated);
    if (expected !== actual) {
      problems.push(
        `placeholder mismatch for ${JSON.stringify(key)} (${REFERENCE_LOCALE}: ${expected || "none"}, ${locale}: ${actual || "none"})`
      );
    }
  }
}

// UI lookup references and backend error keys are collected separately. Neither may use raw
// Japanese text as a lookup key.
const uiLiterals = new Set();
const uiLookups = new Set();
const japaneseUiLookups = [];
for (const file of walk(UI_DIR, [".svelte", ".ts"])) {
  if (UI_SKIP.some((dir) => file.startsWith(dir))) continue;
  const source = readFileSync(file, "utf8");
  for (const literal of stringLiterals(source, { rust: false })) {
    if (!CJK.test(literal)) uiLiterals.add(literal);
  }
  for (const match of source.matchAll(/\bt\(\s*(["'])([^"'\\]*(?:\\.[^"'\\]*)*)\1/g)) {
    uiLookups.add(match[2]);
    if (CJK.test(match[2])) {
      const line = source.slice(0, match.index).split("\n").length;
      japaneseUiLookups.push(`${file}:${line}: ${match[2]}`);
    }
  }
}

const missingUiLookups = [...uiLookups].filter((key) => !referenceKeys.has(key)).sort();
if (missingUiLookups.length > 0) {
  problems.push(
    `ui: ${missingUiLookups.length} lookup key(s) missing from catalogs:\n  ${missingUiLookups.join("\n  ")}`
  );
}

if (japaneseUiLookups.length > 0) {
  problems.push(
    `ui: ${japaneseUiLookups.length} Japanese t() lookup(s); use symbolic locale keys:\n  ${japaneseUiLookups.join("\n  ")}`
  );
}

const backendText = new Set();
const backendKeys = new Set();
const backendInterpolationProblems = [];
for (const file of walk(BACKEND_DIR, [".rs"])) {
  const source = readFileSync(file, "utf8");
  const literals = stringLiterals(source, { rust: true });
  for (const literal of literals) {
    if (CJK.test(literal) && !BACKEND_TEXT_ALLOWLIST.has(literal)) backendText.add(literal);
    if (referenceKeys.has(literal)) backendKeys.add(literal);
  }
  for (const match of source.matchAll(/\blocal_error\(\s*"([^"]+)"/g)) {
    backendKeys.add(match[1]);
  }
  for (const match of source.matchAll(/\b(?:Err|ok_or)\(\s*"([a-z][a-z0-9_]+)"/g)) {
    backendKeys.add(match[1]);
  }
  for (const match of source.matchAll(/\bok_or_else\(\s*\|\|\s*"([a-z][a-z0-9_]+)"/g)) {
    backendKeys.add(match[1]);
  }
  for (const match of source.matchAll(/\blocal_error\s*\(/g)) {
    const prefix = source.slice(Math.max(0, match.index - 16), match.index);
    if (/\bfn\s*$/.test(prefix)) continue;
    const openIndex = source.indexOf("(", match.index);
    const args = callArguments(source, openIndex);
    const keyMatch = args && /^\s*"((?:\\.|[^"\\])*)"\s*,/.exec(args);
    const line = source.slice(0, match.index).split("\n").length;
    if (!keyMatch) {
      backendInterpolationProblems.push(
        `${file}:${line}: local_error must use a literal symbolic key`
      );
      continue;
    }

    const key = keyMatch[1];
    const varsSource = args.slice(keyMatch[0].length);
    const provided = [
      ...new Set([...varsSource.matchAll(/\(\s*"(\w+)"\s*,/g)].map((item) => item[1])),
    ].sort();
    const expected = placeholderNames(referenceMap.get(key) ?? "");
    if (expected.join(",") !== provided.join(",")) {
      backendInterpolationProblems.push(
        `${file}:${line}: local_error("${key}") placeholders [${expected.join(", ")}] do not match vars [${provided.join(", ")}]`
      );
    }
  }
}

const missingBackend = [...backendKeys].filter((key) => !referenceKeys.has(key)).sort();
if (missingBackend.length > 0) {
  problems.push(
    `backend: ${missingBackend.length} error lookup key(s) missing from catalogs:\n  ${missingBackend.join("\n  ")}`
  );
}
if (backendText.size > 0) {
  problems.push(
    `backend: ${backendText.size} unallowlisted Japanese literal(s); use symbolic error keys or document intentional protocol/diagnostic values:\n  ${[...backendText].sort().join("\n  ")}`
  );
}
if (backendInterpolationProblems.length > 0) {
  problems.push(
    `backend: ${backendInterpolationProblems.length} local_error interpolation issue(s):\n  ${backendInterpolationProblems.join("\n  ")}`
  );
}

const unreferenced = keys[REFERENCE_LOCALE].filter(
  (key) => !uiLiterals.has(key) && !backendKeys.has(key)
).sort();
if (unreferenced.length > 0) {
  problems.push(
    `catalog: ${unreferenced.length} key(s) not used by the UI or backend:\n  ${unreferenced.join("\n  ")}`
  );
}

if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}

console.log(
  `locale catalogs match (${keys[REFERENCE_LOCALE].length} keys each in ${Object.keys(CATALOGS).join(", ")}, ${backendKeys.size} backend keys covered)`
);
