import js from "@eslint/js";
import prettier from "eslint-config-prettier";
import svelte from "eslint-plugin-svelte";
import globals from "globals";
import { defineConfig, includeIgnoreFile } from "eslint/config";
import { fileURLToPath } from "node:url";
import ts from "typescript-eslint";

function warnOnly(configs) {
    return configs.map((config) => ({
        ...config,
        rules: Object.fromEntries(
            Object.entries(config.rules ?? {}).map(([rule, setting]) => {
                if (setting === "error") return [rule, "warn"];

                if (Array.isArray(setting) && setting[0] === "error") {
                    return [rule, ["warn", ...setting.slice(1)]];
                }

                return [rule, setting];
            }),
        ),
    }));
}

export default defineConfig([
    includeIgnoreFile(fileURLToPath(new URL(".gitignore", import.meta.url))),
    {
        ignores: ["**/crates/**", "**/src-tauri/**", "**/*.rs", "**/lib/components/ui/**"],
    },
    ...warnOnly([js.configs.recommended, ...ts.configs.recommended, ...svelte.configs.recommended]),
    {
        files: ["**/*.svelte", "**/*.svelte.ts", "**/*.svelte.js"],
        languageOptions: {
            parserOptions: {
                parser: ts.parser,
            },
        },
    },
    prettier,
    ...svelte.configs.prettier,
    {
        languageOptions: {
            globals: {
                ...globals.browser,
                ...globals.node,
            },
        },
        rules: {
            "svelte/no-navigation-without-resolve": "off",

            "no-undef": "error",
            "no-unreachable": "error",
            "no-constant-condition": "error",
            "no-unsafe-finally": "error",
        },
    },
]);
