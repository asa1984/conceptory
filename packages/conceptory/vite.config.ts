import { defineConfig } from "vite-plus";
import type { UserConfig } from "vite-plus";

const config: UserConfig = defineConfig({
  pack: {
    entry: {
      lint: "src/lint.ts",
      fmt: "src/fmt.ts",
      test: "src/test.ts",
      "preset-textlint": "src/preset-textlint.ts",
    },
    dts: true,
  },
  run: {
    tasks: {
      build: {
        command: "vp pack",
      },
    },
  },
});

export default config;
