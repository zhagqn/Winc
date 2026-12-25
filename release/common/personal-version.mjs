import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { root, workspaceVersion } from "./version.mjs";
import { msiVersion } from "./config.mjs";

const base = workspaceVersion();
const revision = process.env.GITHUB_RUN_NUMBER;
if (!/^[0-9]+[.][0-9]+[.][0-9]+$/.test(base) || !/^[1-9][0-9]*$/.test(revision ?? "")) {
  throw new Error("Personal releases require a stable upstream VERSION and a positive run number");
}
const version = base + "-r." + revision;
msiVersion(version);
writeFileSync(join(root, "VERSION"), version + "\n");
console.log(version);
