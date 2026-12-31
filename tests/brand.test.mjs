// What ships must not carry the base app's name, servers or signing account.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, existsSync } from "node:fs";

const read = (p) => readFileSync(p, "utf8");
const walk = (d) =>
  readdirSync(d, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(`${d}/${e.name}`) : [`${d}/${e.name}`],
  );

test("no server, repository or signing account of the base app", () => {
  const bad =
    /blob\.handy\.computer|handy\.computer\/|github\.com\/cjpais\/Handy|com\.pais\.handy|trusted-signing|CJ-Signing/;
  const files = [
    ...walk("src"),
    ...walk("src-tauri/src"),
    ...walk("src-tauri/nsis"),
    ...walk("src-tauri/capabilities"),
    "src-tauri/tauri.conf.json",
    "src-tauri/Cargo.toml",
    "index.html",
  ].filter((f) => /\.(rs|tsx?|json|nsi|toml|html)$/.test(f));
  assert.deepEqual(
    files.filter((f) => bad.test(read(f))),
    [],
  );
});

test("the app never says the base app's name in any language", () => {
  const files = walk("src/i18n/locales").filter((f) => f.endsWith(".json"));
  assert.ok(files.length > 10);
  assert.deepEqual(
    files.filter((f) => /Handy(?!Keys)/.test(read(f))),
    [],
  );
});

test("updates are off and nothing is signed with someone else's key", () => {
  const conf = JSON.parse(read("src-tauri/tauri.conf.json"));
  assert.equal(conf.productName, "VoxPlume");
  assert.equal(conf.identifier, "app.voxplume.desktop");
  assert.equal(conf.plugins?.updater, undefined);
  assert.equal(conf.bundle.createUpdaterArtifacts, false);
  assert.equal(conf.bundle.windows.signCommand, undefined);
});

test("the licence notice the licence requires is kept and shown", () => {
  assert.match(read("LICENSE"), /Copyright \(c\) 2025 CJ Pais/);
  assert.ok(existsSync("src/components/settings/about/Licences.tsx"));
});

// The base app's licence excludes its logo, mascot and brand assets.
test("the base app's mascot and accent colours are gone", () => {
  const icons = walk("src/components/icons");
  assert.deepEqual(
    icons.filter((f) => /Handy(Mascot|Hand|TextLogo)/.test(f)),
    [],
  );
  const pink = /#faa2ca|#f28cbb|#da5893|250, ?162, ?202|242, ?140, ?187/i;
  const files = walk("src").filter((f) => /\.(css|tsx?)$/.test(f));
  assert.deepEqual(
    files.filter((f) => pink.test(read(f))),
    [],
  );
});
