import { readFileSync } from "node:fs";

const frontend = readFileSync(new URL("../src/lib/api.ts", import.meta.url), "utf8");
const backend = readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");

const frontendCommands = new Set(
  [...frontend.matchAll(/\binvoke(?:<[\s\S]*?>)?\s*\(\s*["']([a-z0-9_]+)["']/g)].map(
    (match) => match[1]
  )
);

const handler = backend.match(/tauri::generate_handler!\s*\[([\s\S]*?)\]\s*\)/);
if (!handler) {
  console.error("Could not find the Tauri command handler registration in src-tauri/src/lib.rs.");
  process.exitCode = 1;
} else {
  const registeredCommands = new Set(
    [...handler[1].replace(/\/\/[^\n]*/g, "").matchAll(/(?:[A-Za-z_]\w*::)*([A-Za-z_]\w*)/g)].map(
      (match) => match[1]
    )
  );
  const missing = [...frontendCommands].filter((command) => !registeredCommands.has(command));
  const unused = [...registeredCommands].filter((command) => !frontendCommands.has(command));

  if (missing.length > 0 || unused.length > 0) {
    if (missing.length > 0) {
      console.error(`Frontend commands missing from Tauri registration: ${missing.join(", ")}`);
    }
    if (unused.length > 0) {
      console.error(
        `Registered Tauri commands missing from the frontend API: ${unused.join(", ")}`
      );
    }
    process.exitCode = 1;
  } else {
    console.log(`Tauri command contract matches (${frontendCommands.size} commands).`);
  }
}
