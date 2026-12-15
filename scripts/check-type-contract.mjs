// Frontend/backend data contract check.
//
// TypeScript interfaces mirror serialized Rust structs without a code generator, so a renamed
// or added field can silently drift. This script compares the fields of the contracts below in
// both directions.
import { readFileSync } from "node:fs";

const root = new URL("../", import.meta.url);
const read = (file) => readFileSync(new URL(file, root), "utf8");

const rustSources = new Map();
const tsSources = new Map();
const source = (cache, file) => {
  if (!cache.has(file)) cache.set(file, read(file));
  return cache.get(file);
};

/** Fields declared directly inside a named Rust struct. */
function rustFields(file, name) {
  const text = source(rustSources, file);
  const pattern = new RegExp(`(?:pub(?:\\([^)]*\\))?\\s+)?struct\\s+${name}\\b[^{]*\\{`, "m");
  const match = pattern.exec(text);
  if (!match) throw new Error(`Could not find Rust struct ${name} in ${file}`);
  let depth = 1;
  let body = "";
  for (let index = match.index + match[0].length; index < text.length; index += 1) {
    const char = text[index];
    if (char === "{") depth += 1;
    else if (char === "}" && --depth === 0) break;
    body += char;
  }
  return [...body.matchAll(/^\s*(?:pub(?:\([^)]*\))?\s+)?([a-z_][a-z0-9_]*)\s*:/gm)].map(
    (item) => item[1]
  );
}

/** Property names declared directly inside a named TypeScript interface. */
function tsFields(file, name) {
  const text = source(tsSources, file);
  const pattern = new RegExp(`(?:export\\s+)?interface\\s+${name}\\b[^{]*\\{`, "m");
  const match = pattern.exec(text);
  if (!match) throw new Error(`Could not find TS interface ${name} in ${file}`);
  let depth = 1;
  let body = "";
  for (let index = match.index + match[0].length; index < text.length; index += 1) {
    const char = text[index];
    if (char === "{") depth += 1;
    else if (char === "}" && --depth === 0) break;
    body += char;
  }
  return [...body.matchAll(/^\s*([A-Za-z_][A-Za-z0-9_]*)\??\s*:/gm)].map((item) => item[1]);
}

const contracts = [
  ["RunnerInfo", "src-tauri/src/runner.rs", "src/lib/types/runtime.ts"],
  ["RunnerSettings", "src-tauri/src/runner.rs", "src/lib/types/runtime.ts"],
  ["UmuStatus", "src-tauri/src/umu.rs", "src/lib/types/runtime.ts"],
  ["D3dStatus", "src-tauri/src/d3d.rs", "src/lib/types/runtime.ts"],
  ["LinuxRuntimeDiagnostics", "src-tauri/src/linux_diagnostics.rs", "src/lib/types/runtime.ts"],
  ["DiagnosticsReport", "src-tauri/src/lib.rs", "src/lib/types/runtime.ts"],
  ["PrefixReset", "src-tauri/src/lib.rs", "src/lib/types/runtime.ts"],
  ["PortalLabels", "src-tauri/src/lib.rs", "src/lib/types/runtime.ts"],
  ["TrayMenuLabels", "src-tauri/src/lib.rs", "src/lib/types/runtime.ts"],
  ["DownloadProgress", "src-tauri/src/downloader.rs", "src/lib/types/runtime.ts"],
  ["SavedDownload", "src-tauri/src/download_commands.rs", "src/lib/types/runtime.ts"],
  ["ActivationProduct", "src-tauri/src/dmm_api/types/library.rs", "src/lib/types/runtime.ts"],
  ["ActivationConfirm", "src-tauri/src/dmm_api/types/library.rs", "src/lib/types/runtime.ts"],
  [
    "ShortcutState",
    "src-tauri/src/desktop_entry.rs",
    "src/lib/types/runtime.ts",
    "GameShortcutState",
  ],
  ["GameCustomConfig", "src-tauri/src/lib.rs", "src/lib/types/runtime.ts"],
  ["VerifyResult", "src-tauri/src/lib.rs", "src/lib/types/runtime.ts"],
  ["ParsedDmmUri", "src-tauri/src/uri_scheme.rs", "src/lib/types/runtime.ts"],
  ["LibraryViewPreferences", "src-tauri/src/config_commands.rs", "src/lib/types/runtime.ts"],
  ["GameUpdateStatus", "src-tauri/src/lib.rs", "src/lib/types/library.ts"],
];

const problems = [];
for (const [name, rustFile, tsFile, tsName = name] of contracts) {
  try {
    const rust = new Set(rustFields(rustFile, name));
    const ts = new Set(tsFields(tsFile, tsName));
    const missingInRust = [...ts].filter((field) => !rust.has(field));
    const missingInTs = [...rust].filter((field) => !ts.has(field));
    if (missingInRust.length > 0) {
      problems.push(`${name}: TS fields missing from ${rustFile}: ${missingInRust.join(", ")}`);
    }
    if (missingInTs.length > 0) {
      problems.push(`${name}: Rust fields missing from ${tsFile}: ${missingInTs.join(", ")}`);
    }
  } catch (error) {
    problems.push(error.message);
  }
}

if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log(`Type contracts match (${contracts.length} shared structs).`);
