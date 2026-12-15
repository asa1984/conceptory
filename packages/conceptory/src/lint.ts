/**
 * The oxlint baseline.
 *
 * Categories that can be enforced as rules (correctness, suspicious, pedantic, perf, nursery) are
 * enabled as a whole. Rules from style, which is about coding preferences, and from restriction,
 * which bans specific features, are picked individually. Within the wholly enabled categories,
 * only the rules that don't fit this policy are disabled.
 */

import type { OxlintConfig } from "vite-plus/lint";

import { restrictionRules } from "./lint/restriction.ts";
import { styleRules } from "./lint/style.ts";

export { libraryLint } from "./lint/library.ts";
export { reactLint } from "./lint/react.ts";
export { testLint } from "./lint/vitest.ts";

/** Categories enabled as a whole. */
export const enabledCategories = [
  "correctness",
  "suspicious",
  "pedantic",
  "perf",
  "nursery",
] as const;

/** Enabled plugins. reactLint adds react and jsx-a11y, and testLint adds vitest. */
export const basePlugins = [
  "eslint",
  "typescript",
  "unicorn",
  "oxc",
  "import",
  "promise",
  "node",
  "jsdoc",
] as const;

/** Rules excluded from the wholly enabled categories. */
const categoryExceptions = {
  // Nearly every function taking DOM or third-party types violates it, making it impractical.
  "typescript/prefer-readonly-parameter-types": "off",
  // It ignores types and falsely reports runtime globals such as document and fetch as undefined.
  // The TypeScript type checker detects undefined names.
  "eslint/no-undef": "off",
  // Types already describe parameters and return values, so don't repeat them in JSDoc.
  "jsdoc/require-param": "off",
  "jsdoc/require-param-type": "off",
  "jsdoc/require-returns": "off",
  "jsdoc/require-returns-type": "off",
  "jsdoc/require-throws-type": "off",
  "jsdoc/require-yields-type": "off",
  // It reports a value and a type sharing a name as a redeclaration. The TypeScript type checker
  // detects actual redeclarations.
  "eslint/no-redeclare": "off",
  // Other rules report the same code, so a disable comment would have to name both. The type-aware
  // typescript rules replace the first three.
  "eslint/require-await": "off",
  "eslint/no-throw-literal": "off",
  "eslint/prefer-promise-reject-errors": "off",
  "eslint/no-negated-condition": "off",
  // Comments such as TODO record remaining work next to the code it concerns.
  "eslint/no-warning-comments": "off",
  // It doesn't understand exhaustive switches, so functions that return in every case violate it.
  // noImplicitReturns and switch-exhaustiveness-check detect missing returns.
  "typescript/consistent-return": "off",
  // It judges by method name alone, so it also flags non-DOM APIs such as Cytoscape.js's
  // getElementById, and its autofix breaks them.
  "unicorn/prefer-query-selector": "off",
  // Line counts measure formatting and markup rather than complexity, and splitting code to meet
  // them scatters it. Limits on nesting keep complexity in check instead.
  "eslint/max-lines": "off",
  "eslint/max-lines-per-function": "off",
  // Modules are divided by cohesion, not by the number of classes. Closely related classes, such
  // as a family of error classes, belong in one module.
  "eslint/max-classes-per-file": "off",
  // The number of imported modules doesn't measure coupling, and splitting a module to reduce it
  // hides dependencies behind intermediate modules instead of removing them.
  "import/max-dependencies": "off",
} as const;

export const lint: OxlintConfig & Required<Pick<OxlintConfig, "overrides">> = {
  plugins: [...basePlugins],
  categories: Object.fromEntries(enabledCategories.map((category) => [category, "error"])),
  options: {
    typeAware: true,
    typeCheck: true,
    reportUnusedDisableDirectives: "error",
  },
  rules: {
    ...categoryExceptions,
    ...styleRules,
    ...restrictionRules,
    // An argument for a required parameter whose type includes undefined can't be omitted.
    "unicorn/no-useless-undefined": ["error", { checkArguments: false }],
    // Event handlers such as () => setOpen(true) are idiomatic.
    "typescript/no-confusing-void-expression": ["error", { ignoreArrowShorthand: true }],
    // CSS takes effect just by being imported.
    "import/no-unassigned-import": ["error", { allow: ["**/*.css", "**/style/*"] }],
  },
  overrides: [
    {
      // Tool config files require a default export.
      files: ["**/*.config.{ts,mts,js,mjs}"],
      rules: {
        "import/no-default-export": "off",
      },
    },
  ],
};
