<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import {
        ChevronRight,
        FolderOpen,
        File,
        Clipboard,
        X,
        Download,
    } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import { onMount } from "svelte";
    import { installConfig, installConfigService } from "../_store";
    import { commands } from "$lib/bindings";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";
    import { listen } from "@tauri-apps/api/event";
    import * as Progress from "$lib/components/ui/progress";

    onMount(() => {
        installConfigService.reset();
    });

    let input = $state("");
    let inputError = $state(false);
    let isDownloading = $state(false);
    let isLoading = $state(false);
    let downloadProgress = $state<{
        downloaded: number;
        total: number;
        percentage: number;
    } | null>(null);

    async function handlePaste() {
        const text = await readText();
        if (text) {
            input = text;
            inputError = false;
        }
    }

    function handleClear() {
        input = "";
        inputError = false;
    }

    async function selectFolder() {
        const selected = await open({
            multiple: false,
            directory: true,
        });
        if (selected) {
            input = selected;
            inputError = false;
        }
    }

    async function selectFile() {
        const selected = await open({
            multiple: false,
            directory: false,
            filters: [
                {
                    name: "All Supported Files",
                    extensions: [
                        "exe",
                        "msi",
                        "zip",
                        "7z",
                        "rar",
                        "tar",
                        "gz",
                        "bz2",
                        "xz",
                        "cab",
                    ],
                },
                {
                    name: "Executable Files",
                    extensions: ["exe", "msi"],
                },
                {
                    name: "Archive Files",
                    extensions: [
                        "zip",
                        "7z",
                        "rar",
                        "tar",
                        "gz",
                        "bz2",
                        "xz",
                        "cab",
                    ],
                },
                {
                    name: "All Files",
                    extensions: ["*"],
                },
            ],
        });
        if (selected) {
            input = selected;
            inputError = false;
        }
    }

    async function handleContinue() {
        isDownloading = false;
        downloadProgress = null;
        inputError = false;

        const unlisten = await listen<{
            downloaded: number;
            total: number;
            percentage: number;
        }>("download-progress", (event) => {
            isDownloading = true;
            downloadProgress = event.payload;
        });

        try {
            const inputType = await commands.inferSource(input);
            unlisten();
            isDownloading = false;
            downloadProgress = null;

            if (inputType) {
                const [source, url] = inputType;
                if (url) {
                    $installConfig.url = url;
                }
                $installConfig.source = source;

                if ("Archive" in source || "Folder" in source) {
                    isLoading = true;
                    try {
                        const path =
                            "Archive" in source
                                ? source.Archive.path
                                : source.Folder.path;
                        const fileTree = await commands.buildFileTree(
                            path,
                            $installConfig.archive_password,
                        );

                        const exeFiles = fileTree.filter(
                            (node) =>
                                node.node_type === "file" &&
                                node.path.toLowerCase().endsWith(".exe"),
                        );

                        if (exeFiles.length === 1) {
                            if ("Archive" in source) {
                                source.Archive.exe_path = exeFiles[0].path;
                            } else {
                                source.Folder.exe_path = exeFiles[0].path;
                            }
                            $installConfig.source = source;

                            const details = await commands.getMetadata({
                                archive_path: path,
                                executable_path: exeFiles[0].path,
                                password: $installConfig.archive_password,
                            });

                            $installConfig.info.name = details.product_name;
                            $installConfig.info.version = details.version;
                            $installConfig.info.publisher = details.copyright;
                            $installConfig.info.icon = details.icon_data_url;

                            goto("/install/config");
                        } else {
                            goto("/install/preview");
                        }
                    } finally {
                        isLoading = false;
                    }
                } else {
                    goto("/install/config");
                }
            } else {
                inputError = true;
            }
        } catch (error) {
            unlisten();
            isDownloading = false;
            downloadProgress = null;
            isLoading = false;
            console.error(error);
            inputError = true;
        }
    }
</script>

<div
    class="flex h-full flex-col items-center justify-center overflow-y-auto p-8"
>
    <div class="flex w-full max-w-4xl flex-col gap-6">
        <Card.Root>
            <Card.Header class="space-y-2 pb-6">
                <Card.Title class="text-2xl font-bold"
                    >Install Application</Card.Title
                >
                <p class="text-muted-foreground text-sm">
                    Enter a folder path, file path, or download URL to get
                    started
                </p>
            </Card.Header>
            <Card.Content>
                <div class="flex flex-col gap-6">
                    <div class="flex flex-col gap-3">
                        <div class="flex gap-2">
                            <Input
                                bind:value={input}
                                placeholder="Enter folder path, file path, or URL (GitHub, SourceForge, etc.)..."
                                class="h-12 flex-1 text-base"
                                data-invalid={inputError}
                                disabled={isDownloading || isLoading}
                            />
                            <Button
                                onclick={handlePaste}
                                variant="outline"
                                class="h-12 px-3"
                                title="Paste"
                                disabled={isDownloading || isLoading}
                            >
                                <Clipboard class="size-4" />
                            </Button>
                            <Button
                                onclick={handleClear}
                                variant="outline"
                                class="h-12 px-3"
                                title="Clear"
                                disabled={isDownloading || isLoading}
                            >
                                <X class="size-4" />
                            </Button>
                        </div>
                        <div class="flex gap-3">
                            <Button
                                onclick={selectFile}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                                disabled={isDownloading || isLoading}
                            >
                                <File class="size-4" />
                                Browse Files
                            </Button>
                            <Button
                                onclick={selectFolder}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                                disabled={isDownloading || isLoading}
                            >
                                <FolderOpen class="size-4" />
                                Browse Folders
                            </Button>
                        </div>
                    </div>
                    {#if isDownloading && downloadProgress}
                        <div
                            class="bg-muted/50 flex flex-col gap-2 rounded-lg border p-4"
                        >
                            <div
                                class="flex items-center gap-2 text-sm font-medium"
                            >
                                <Download class="size-4 animate-pulse" />
                                <span>Downloading...</span>
                                <span class="ml-auto tabular-nums"
                                    >{downloadProgress.percentage.toFixed(
                                        1,
                                    )}%</span
                                >
                            </div>
                            <Progress.Root
                                value={downloadProgress.percentage}
                                max={100}
                                class="h-2"
                            />
                            <div
                                class="text-muted-foreground text-xs tabular-nums"
                            >
                                {(
                                    downloadProgress.downloaded /
                                    1024 /
                                    1024
                                ).toFixed(2)} MB / {(
                                    downloadProgress.total /
                                    1024 /
                                    1024
                                ).toFixed(2)} MB
                            </div>
                        </div>
                    {:else if isLoading}
                        <div
                            class="bg-muted/50 flex flex-col gap-2 rounded-lg border p-4"
                        >
                            <div
                                class="flex items-center gap-2 text-sm font-medium"
                            >
                                <div
                                    class="border-primary size-4 animate-spin rounded-full border-2 border-t-transparent"
                                ></div>
                                <span>Loading archive...</span>
                            </div>
                            <p class="text-muted-foreground text-xs">
                                Analyzing archive contents to check for
                                executables
                            </p>
                        </div>
                    {/if}
                    <div class="flex justify-end pt-2">
                        <Button
                            onclick={handleContinue}
                            disabled={!input || isDownloading || isLoading}
                            class="h-11 gap-2 px-8 text-base"
                            size="lg"
                        >
                            {#if isLoading}
                                <span
                                    class="size-5 animate-spin rounded-full border-2 border-white border-t-transparent"
                                ></span>
                            {/if}
                            Continue
                            {#if !isLoading}
                                <ChevronRight class="size-5" />
                            {/if}
                        </Button>
                    </div>
                </div>
            </Card.Content>
        </Card.Root>
    </div>
</div>
