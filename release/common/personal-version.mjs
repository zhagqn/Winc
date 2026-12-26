import { execFileSync } from "node:child_process";
import { appendFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { root, workspaceVersion } from "./version.mjs";
import { msiVersion } from "./config.mjs";

export function nextVersion(base, refs) {
  if (!/^\d+\.\d+\.\d+$/.test(base)) throw new Error("Personal releases require a stable upstream VERSION");
  const parts = base.split(".").map(Number);
  let revision = 0;
  for (const line of refs.split(/\r?\n/)) {
    const match = /\srefs\/tags\/personal-(\d+)\.(\d+)\.(\d+)-r\.([1-9]\d*)$/.exec(line);
    if (!match) continue;
    const [major, minor, patch, number] = match.slice(1).map(Number);
    const diff = major - parts[0] || minor - parts[1] || patch - parts[2];
    if (diff > 0) throw new Error(`Cannot publish ${base} over a newer personal release: ${match[0].trim()}`);
    if (diff === 0) revision = Math.max(revision, number);
  }
  const version = `${base}-r.${revision + 1}`;
  msiVersion(version);
  return version;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const base = workspaceVersion();
  if (process.argv[2] === "--next") {
    const refs = execFileSync("git", ["ls-remote", "--tags", "--refs", "origin", "refs/tags/personal-*-r.*"], { encoding: "utf8" });
    const version = nextVersion(base, refs);
    appendFileSync(process.env.GITHUB_OUTPUT, `version=${version}\n`);
    console.log(version);
  } else {
    const version = process.argv[2] ?? "";
    if (!version.startsWith(base + "-r.") || !/^\d+\.\d+\.\d+-r\.[1-9]\d*$/.test(version)) {
      throw new Error("Expected a personal version for the checked-out VERSION");
    }
    msiVersion(version);
    writeFileSync(join(root, "VERSION"), version + "\n");
    console.log(version);
  }
}
