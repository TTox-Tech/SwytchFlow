// Download the Swytchcode CLI binary for a platform, check it against the sha512 in swy-pins.json, and place it
// where Tauri expects its sidecar: app/src-tauri/binaries/swy-<target-triple>[.exe].
// Usage: node scripts/fetch-swy.mjs [linux-x64|win32-x64|linux-arm64|win32-arm64]
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { readFileSync, mkdtempSync, writeFileSync, copyFileSync, chmodSync, mkdirSync, readdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// Pin: bump deliberately, after reading the changelog. The hashes are kept here, not read from the
// registry with the file, so a changed package can't bring its own hash. To bump, copy
// dist.integrity of all four packages: npm view swytchcode-cli-linux-x64@VERSION dist.integrity
const { version: VERSION, sha512: SHA512 } = JSON.parse(readFileSync(new URL("./swy-pins.json", import.meta.url), "utf8"));
const plat = process.argv[2] ?? `${process.platform}-${process.arch}`;
const triples = {
  "linux-x64": "x86_64-unknown-linux-gnu", "linux-arm64": "aarch64-unknown-linux-gnu",
  "win32-x64": "x86_64-pc-windows-msvc", "win32-arm64": "aarch64-pc-windows-msvc",
};
if (!Object.hasOwn(triples, plat)) throw new Error(`unsupported platform ${plat}`);
const pkg = `swytchcode-cli-${plat}`;
const url = `https://registry.npmjs.org/${pkg}/-/${pkg}-${VERSION}.tgz`;
const res = await fetch(url);
if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`);
const tgz = Buffer.from(await res.arrayBuffer());
if (createHash("sha512").update(tgz).digest("base64") !== SHA512[plat]) throw new Error(`integrity mismatch for ${pkg}@${VERSION}`);

const dir = mkdtempSync(join(tmpdir(), "swy-"));
writeFileSync(join(dir, "p.tgz"), tgz);
execFileSync("tar", ["-xzf", "p.tgz"], { cwd: dir });
const win = plat.startsWith("win32");
const bin = readdirSync(join(dir, "package", "bin")).find(f => f.startsWith("swytchcode"));
const outDir = new URL("../app/src-tauri/binaries/", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1");
mkdirSync(outDir, { recursive: true });
const out = join(outDir, `swy-${triples[plat]}${win ? ".exe" : ""}`);
copyFileSync(join(dir, "package", "bin", bin), out);
if (!win) chmodSync(out, 0o755);
console.log(`${pkg}@${VERSION} verified (sha512) -> ${out}`);
