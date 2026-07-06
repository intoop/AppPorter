import { defineSource, defineConfigPage } from "source-sdk";

export default defineSource({
    name: "GitHub Release",
    version: "0.1.0",
    author: "intoop",
    description: "Download and update from GitHub Release",

    inputs: {
        url: {},
        string: {},
    },

    async get({ inputValue }) {
        const { httpFetch, sysArch } = await import("source-helpers");

        let owner: string;
        let repo: string;

        if (inputValue.type === "url") {
            const match = inputValue.url.match(/github\.com\/([^/]+)\/([^/]+?)(?:\.git)?\/?$/);
            if (!match) {
                throw new Error(`Not a valid GitHub repository URL: ${inputValue.url}`);
            }
            [, owner, repo] = match;
        } else {
            const match = inputValue.value.match(/^([^/]+)\/([^/]+)$/);
            if (!match) {
                throw new Error(`Expected "owner/repo" format, got: ${inputValue.value}`);
            }
            [, owner, repo] = match;
        }

        const releaseUrl = `https://api.github.com/repos/${owner}/${repo}/releases/latest`;

        const { status, body } = await httpFetch(releaseUrl);
        if (status !== 200) {
            throw new Error(`GitHub API request failed with status ${status}: ${releaseUrl}`);
        }

        const release = JSON.parse(body) as {
            assets: { name: string; browser_download_url: string }[];
        };

        const archTokens: Record<string, string[]> = {
            x64: ["x64", "amd64", "x86_64", "win64"],
            arm64: ["arm64", "aarch64"],
            x86: ["x86", "win32", "i686"],
        };
        const tokens = archTokens[sysArch()] ?? [sysArch()];

        const candidates = release.assets.map((asset) => asset.name);

        const default_value =
            candidates.find((name) => tokens.some((token) => name.toLowerCase().includes(token))) ??
            candidates[0];

        const { asset: assetName } = await defineConfigPage({
            default: {
                asset: {
                    type: {
                        select: {
                            type: "single",
                            options: candidates,
                            expendedByDefault: true,
                        },
                    },
                    default: default_value,
                },
            },
        });

        const asset = release.assets.find((a) => a.name === assetName);

        if (!asset) {
            throw new Error(`No suitable release asset found for ${owner}/${repo}`);
        }

        return { type: "url", url: asset.browser_download_url };
    },
});
