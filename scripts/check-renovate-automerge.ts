// Checks that the crates whose 0.x minor updates renovate.json5 automerges are exactly the crates
// that a test vouches for with a `// renovate-automerge: <crate>, ...` comment in crates/ (ADR 0026
// "Automerge updates of 0.x dependencies and lock files by compatibility and tests").

import { readdirSync, readFileSync } from "node:fs";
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

// renovate-config-validator checks the config, so its contents are trusted without validation.
const config = JSON5.parse<{ packageRules?: PackageRule[] }>(
  readFileSync(join(root, "renovate.json5"), "utf8"),
);

const automerged = new Set(
  (config.packageRules ?? [])
    .filter(
      (rule) =>
        rule.automerge === true &&
        rule.matchManagers?.includes("cargo") === true &&
        rule.matchUpdateTypes?.includes("minor") === true &&
        rule.matchCurrentVersion === String.raw`/^0\./`,
    )
    .flatMap((rule) => rule.matchPackageNames ?? []),
);

const marker = /^\s*\/\/ renovate-automerge: (?<crates>.+)$/gmu;

/** The files under crates/ whose comments vouch for each crate */
const vouched = new Map<string, string[]>();
for (const file of readdirSync(join(root, "crates"), { recursive: true, encoding: "utf8" })) {
  if (!file.endsWith(".rs")) {
    continue;
  }
  const path = join("crates", file);
  for (const match of readFileSync(join(root, path), "utf8").matchAll(marker)) {
    for (const crate of (match.groups?.["crates"] ?? "").split(",")) {
      const name = crate.trim();
      vouched.set(name, [...(vouched.get(name) ?? []), path]);
    }
  }
}

const violations: string[] = [];
for (const crate of automerged) {
  if (!vouched.has(crate)) {
    violations.push(`${crate}: \`// renovate-automerge: ${crate}\` を書いたテストがありません`);
  }
}
for (const [crate, paths] of vouched) {
  if (!automerged.has(crate)) {
    violations.push(
      `${paths.join(", ")}: ${crate} が renovate.json5 で自動マージの対象になっていません`,
    );
  }
}

if (violations.length > 0) {
  console.error(
    "renovate.json5 で 0.x の minor の更新を自動マージする crate と、テストの renovate-automerge のコメントが一致しません。",
  );
  for (const violation of violations) {
    console.error(`  ${violation}`);
  }
  process.exitCode = 1;
}
