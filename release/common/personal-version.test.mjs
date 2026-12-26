import assert from "node:assert/strict";
import test from "node:test";
import { nextVersion } from "./personal-version.mjs";
import { msiVersion } from "./config.mjs";
import { sparkleVersion } from "./version.mjs";

const refs = ["personal-0.3.1030-r.22", "personal-0.3.1030-r.9", "personal-0.3.1029-r.99", "v0.3.1030"]
  .map((tag) => "abc\trefs/tags/" + tag).join("\n");

test("continue from the largest revision for the same upstream version", () => {
  assert.equal(nextVersion("0.3.1030", refs), "0.3.1030-r.23");
  assert.equal(nextVersion("0.3.1030", ""), "0.3.1030-r.1");
});

test("reset on a new upstream version while keeping numeric update ordering", () => {
  for (const base of ["0.3.1031", "0.4.0", "1.0.0"]) {
    const version = nextVersion(base, refs);
    assert.equal(version, base + "-r.1");
    for (const convert of [sparkleVersion, msiVersion]) {
      assert.equal(convert(version), base + ".1");
      assert.ok(convert(version).localeCompare(convert("0.3.1030-r.22"), "en", { numeric: true }) > 0);
    }
  }
});

test("reject stale bases, unstable versions and revision overflow", () => {
  assert.throws(() => nextVersion("0.3.999", refs), /newer/);
  assert.throws(() => nextVersion("0.3.1031-beta", refs), /stable/);
  assert.throws(() => nextVersion("0.3.1030", refs + "\nabc\trefs/tags/personal-0.3.1030-r.65535"), /65535/);
});
