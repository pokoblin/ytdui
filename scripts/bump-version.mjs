import fs from "node:fs";
import path from "node:path";

const root = process.cwd();

const packageJsonPath = path.join(root, "package.json");
const cargoTomlPath = path.join(root, "src-tauri", "Cargo.toml");
const tauriConfPath = path.join(root, "src-tauri", "tauri.conf.json");
const versionTsPath = path.join(root, "src", "version.ts");

const pkg = JSON.parse(fs.readFileSync(packageJsonPath, "utf8"));
const semverPattern = /^\d+\.\d+\.\d+$/;
const argv = process.argv.slice(2);
const firstArg = (argv[0] || "").trim();
const syncOnly = firstArg === "--sync";
const explicitVersion = !syncOnly && firstArg.length > 0 ? firstArg : null;

if (process.env.SKIP_VERSION_BUMP === "1" && !explicitVersion && !syncOnly) {
  console.log("version bump skipped (SKIP_VERSION_BUMP=1)");
  process.exit(0);
}

let nextVersion = "";
if (syncOnly) {
  nextVersion = String(pkg.version).trim();
  if (!semverPattern.test(nextVersion)) {
    throw new Error(`version must be semver x.y.z, got: ${pkg.version}`);
  }
} else if (explicitVersion) {
  if (!semverPattern.test(explicitVersion)) {
    throw new Error(`invalid explicit version: ${explicitVersion} (expect x.y.z)`);
  }
  nextVersion = explicitVersion;
  if (pkg.version !== nextVersion) {
    pkg.version = nextVersion;
    fs.writeFileSync(packageJsonPath, `${JSON.stringify(pkg, null, 2)}\n`);
  }
} else {
  const parts = String(pkg.version).split(".");
  if (parts.length !== 3) {
    throw new Error(`version must be semver x.y.z, got: ${pkg.version}`);
  }

  const [major, minor, patch] = parts.map((v) => Number(v));
  if ([major, minor, patch].some((v) => Number.isNaN(v))) {
    throw new Error(`invalid semver version: ${pkg.version}`);
  }

  nextVersion = `${major}.${minor}.${patch + 1}`;
  pkg.version = nextVersion;
  fs.writeFileSync(packageJsonPath, `${JSON.stringify(pkg, null, 2)}\n`);
}

const cargo = fs.readFileSync(cargoTomlPath, "utf8");
if (!/^version\s*=\s*".*"$/m.test(cargo)) {
  throw new Error("failed to update version in src-tauri/Cargo.toml");
}
const nextCargo = cargo.replace(/^version\s*=\s*".*"$/m, `version = "${nextVersion}"`);
fs.writeFileSync(cargoTomlPath, nextCargo);

const tauriConf = JSON.parse(fs.readFileSync(tauriConfPath, "utf8"));
tauriConf.version = nextVersion;
fs.writeFileSync(tauriConfPath, `${JSON.stringify(tauriConf, null, 2)}\n`);

fs.writeFileSync(versionTsPath, `export const APP_VERSION = "${nextVersion}";\n`);

if (syncOnly) {
  console.log(`version synced to ${nextVersion}`);
} else if (explicitVersion) {
  console.log(`version set to ${nextVersion}`);
} else {
  console.log(`version bumped to ${nextVersion}`);
}
