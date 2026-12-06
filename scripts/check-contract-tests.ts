// Checks that the crates whose 0.x minor updates renovate.json5 automerges are exactly the crates
// that have a contract test, crates/*/tests/contract_<crate>.rs with hyphens in the crate name
// replaced by underscores (ADR 0026 "Automerge updates of 0.x dependencies and lock files by
// compatibility and contract tests").

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import JSON5 from "json5";

type PackageRule = {
  matchManagers?: string[];
  matchPackageNames?: string[];
  matchUpdateTypes?: string[];
  matchCurrentVersion?: string;
  automerge?: boolean;
};

const root = join(import.meta.dirname, "..");

/** Turns a crate name into the identifier that Rust uses for it. */
const identifier = (crate: string): string => crate.replaceAll("-", "_");

// renovate-config-validator checks the config, so its contents are trusted without validation.
const config = JSON5.parse<{ packageRules?: PackageRule[] }>(
  readFileSync(join(root, "renovate.json5"), "utf8"),
);

const automerged = new Map(
  (config.packageRules ?? [])
    .filter(
      (rule) =>
        rule.automerge === true &&
        rule.matchManagers?.includes("cargo") === true &&
        rule.matchUpdateTypes?.includes("minor") === true &&
        rule.matchCurrentVersion === String.raw`/^0\./`,
    )
    .flatMap((rule) => rule.matchPackageNames ?? [])
    .map((crate) => [identifier(crate), crate]),
);

const tested = new Map<string, string>();
for (const member of readdirSync(join(root, "crates"))) {
  const tests = join("crates", member, "tests");
  if (!existsSync(join(root, tests))) {
    continue;
  }
  for (const file of readdirSync(join(root, tests), { withFileTypes: true })) {
    const name = /^contract_(?<crate>\w+)\.rs$/u.exec(file.name)?.groups?.["crate"];
    if (file.isFile() && name !== undefined) {
      tested.set(name, join(tests, file.name));
    }
  }
}

const violations: string[] = [];
for (const [name, crate] of automerged) {
  if (!tested.has(name)) {
    violations.push(`${crate}: 契約テスト crates/*/tests/contract_${name}.rs がありません`);
  }
}
for (const [name, path] of tested) {
  if (!automerged.has(name)) {
    violations.push(`${path}: renovate.json5 で自動マージの対象になっていません`);
  }
}

if (violations.length > 0) {
  console.error(
    "renovate.json5 で 0.x の minor の更新を自動マージする crate と契約テストが一致しません。",
  );
  for (const violation of violations) {
    console.error(`  ${violation}`);
  }
  process.exitCode = 1;
}
