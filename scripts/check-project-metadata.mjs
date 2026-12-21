import { readFileSync } from "node:fs";

const root = new URL("../", import.meta.url);
const read = (file) => readFileSync(new URL(file, root), "utf8");
const readJson = (file) => JSON.parse(read(file));
const project = readJson("package.json");
const packageLock = readJson("package-lock.json");
const tauri = readJson("src-tauri/tauri.conf.json");
const cargoToml = read("src-tauri/Cargo.toml");
const cargoLock = read("src-tauri/Cargo.lock");
const appStream = read("packaging/io.github.tenshou170.dmmgp-native.metainfo.xml");
const readme = read("README.md");
const nixPackage = read("packaging/nix/package.nix");
const nixFlake = read("flake.nix");
const nixShell = read("shell.nix");
const archPackage = read("packaging/arch/PKGBUILD");
const packageBuildScript = read("packaging/build-packages.sh");
const rustBuildScript = read("src-tauri/build.rs");
const sourceTarball = read("packaging/make-source-tarball.sh");

function cargoSection(header) {
  const marker = `${header}\n`;
  const start = cargoToml.indexOf(marker);
  if (start < 0) return "";
  const contentStart = start + marker.length;
  const nextSection = cargoToml.indexOf("\n[", contentStart);
  return cargoToml.slice(contentStart, nextSection < 0 ? undefined : nextSection);
}

function tomlString(section, field) {
  return section.match(new RegExp(`^${field}\\s*=\\s*"([^"]+)"`, "m"))?.[1];
}

const cargoPackage = cargoSection("[package]");
const cargoBinary = cargoSection("[[bin]]");
const cargoLockVersion = cargoLock.match(
  new RegExp(`\\[\\[package\\]\\]\\nname = "${project.name}"\\nversion = "([^"]+)"`)
)?.[1];
const appStreamName = appStream.match(/<name>([^<]+)<\/name>/)?.[1];
const appStreamVersion = appStream.match(/<release\s+version="([^"]+)"/)?.[1];
const appStreamBinary = appStream.match(/<binary>([^<]+)<\/binary>/)?.[1];
const readmeTitle =
  readme.match(/^#\s+(.+)$/m)?.[1]?.trim() ??
  readme.match(/<h1(?:\s[^>]*)?>(.*?)<\/h1>/is)?.[1]?.trim();

const checks = [
  ["package-lock name", packageLock.name, project.name],
  ["package-lock version", packageLock.version, project.version],
  ["package-lock root name", packageLock.packages?.[""]?.name, project.name],
  ["package-lock root version", packageLock.packages?.[""]?.version, project.version],
  ["Cargo package name", tomlString(cargoPackage, "name"), project.name],
  ["Cargo package version", tomlString(cargoPackage, "version"), project.version],
  ["Cargo binary name", tomlString(cargoBinary, "name"), project.name],
  ["Cargo.lock package version", cargoLockVersion, project.version],
  ["Tauri version source", tauri.version, "../package.json"],
  ["Tauri product name", tauri.productName, project.displayName],
  ["Tauri binary name", tauri.mainBinaryName, project.name],
  ["Tauri window title", tauri.app?.windows?.[0]?.title, project.displayName],
  ["README title", readmeTitle, project.displayName],
  ["AppStream name", appStreamName, project.displayName],
  ["AppStream binary", appStreamBinary, project.name],
  ["AppStream release version", appStreamVersion, project.version],
  ["Nix package name source", nixPackage.includes("pname = project.name;"), true],
  ["Nix package version source", nixPackage.includes("version = project.version;"), true],
  [
    "Nix package architecture guard",
    nixPackage.includes('assert stdenv.hostPlatform.system == "x86_64-linux";'),
    true,
  ],
  ["Nix package platform metadata", nixPackage.includes('platforms = [ "x86_64-linux" ];'), true],
  [
    "Package build host architecture guard",
    packageBuildScript.includes('if [[ "$host_arch" != "x86_64" ]]'),
    true,
  ],
  [
    "Rust Linux target architecture guard",
    rustBuildScript.includes('target_os == "linux" && target_arch != "x86_64"'),
    true,
  ],
  [
    "Installable tarball architecture",
    packageBuildScript.includes("x86_64) package_arch=x86_64 ;;") &&
      !packageBuildScript.includes("aarch64) package_arch="),
    true,
  ],
  [
    "Nix flake x86_64 support",
    nixFlake.includes('"x86_64-linux"') && !nixFlake.includes('"aarch64-linux"'),
    true,
  ],
  ["Arch package architectures", archPackage.includes("arch=('x86_64')"), true],
  ["Flake output name source", nixFlake.includes('"${projectName}" ='), true],
  [
    "Flake description",
    nixFlake.match(/^  description = "([^"]+)";/m)?.[1]?.startsWith(`${project.displayName} —`),
    true,
  ],
  ["Nix shell name source", nixShell.includes(")).name;"), true],
  ["Arch package name source", /^pkgname=.*\["name"\]/m.test(archPackage), true],
  ["Arch package version source", /^pkgver=.*\["version"\]/m.test(archPackage), true],
  ["Source archive name source", /^pkgname=.*\["name"\]/m.test(sourceTarball), true],
  ["Source archive version source", /^pkgver=.*\["version"\]/m.test(sourceTarball), true],
];

const failures = checks.filter(([, actual, expected]) => actual !== expected);
if (failures.length > 0) {
  for (const [label, actual, expected] of failures) {
    console.error(
      `${label} mismatch: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`
    );
  }
  process.exitCode = 1;
} else {
  console.log(
    `${project.displayName} (${project.name}) metadata is consistent at ${project.version}.`
  );
}
