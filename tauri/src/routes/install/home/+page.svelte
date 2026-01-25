<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import {
        ChevronRight,
        Clipboard,
        File,
        FolderOpen,
        X,
    } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import { onMount } from "svelte";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";
    import { commands } from "$lib/bindings";
    import type {
        Entries,
        EntryInput,
        JsonValue,
        Metadata,
    } from "$lib/bindings";

    type PorterInstallState = {
        porterIdentifier: string;
        entryInput: EntryInput;
        metadata: Metadata;
        entries: Entries;
        configValues?: Record<string, JsonValue>;
    };

    const STORAGE_KEY = "appporter.install.porter";

    let porters = $state<Metadata[]>([]);
    let input = $state("");
    let inputError = $state(false);

    const canContinue = $derived(Boolean(input));

    onMount(() => {
        loadPorters();
        restoreState();
    });

    async function loadPorters() {
        try {
            porters = await commands.getAllPorterMetadata();
        } catch (error) {
            console.error(error);
            porters = [];
        }
    }

    function restoreState() {
        const raw = sessionStorage.getItem(STORAGE_KEY);
        if (!raw) {
            return;
        }
        try {
            const state = JSON.parse(raw) as PorterInstallState;
            if (state.entryInput.type === "archive") {
                input = state.entryInput.archive_path;
            } else if (state.entryInput.type === "dir") {
                input = state.entryInput.path;
            } else {
                input = state.entryInput.path;
            }
        } catch {
            input = "";
        }
    }

    function persistState(
        porterIdentifier: string,
        entryInput: EntryInput,
        metadata: Metadata,
        entries: Entries,
    ) {
        const state: PorterInstallState = {
            porterIdentifier,
            entryInput,
            metadata,
            entries,
        };
        sessionStorage.setItem(STORAGE_KEY, JSON.stringify(state));
    }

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
            filters: [{ name: "All Files", extensions: ["*"] }],
        });
        if (selected) {
            input = selected;
            inputError = false;
        }
    }

    async function handleContinue() {
        inputError = false;

        if (!input) {
            inputError = true;
            return;
        }

        let detectedEntryType: EntryInput["type"] | null = null;
        let matchedPorter: Metadata | null = null;
        let matchedEntries: Entries | null = null;

        for (const porter of porters) {
            try {
                const entries = await commands.getPorterEntries(
                    porter.identifier,
                );

                const isDirectory =
                    input.includes("\\") && !input.includes(".");
                const extension = input.split(".").pop()?.toLowerCase() || "";
                const archiveExtensions = [
                    "zip",
                    "7z",
                    "rar",
                    "tar",
                    "gz",
                    "bz2",
                    "xz",
                ];
                const isArchive = archiveExtensions.includes(extension);

                if (isArchive && entries.archive) {
                    const filterExtensions = entries.archive.filter_extensions;
                    if (
                        filterExtensions.length === 0 ||
                        filterExtensions.includes(extension)
                    ) {
                        detectedEntryType = "archive";
                        matchedPorter = porter;
                        matchedEntries = entries;
                        break;
                    }
                } else if (isDirectory && entries.dir) {
                    detectedEntryType = "dir";
                    matchedPorter = porter;
                    matchedEntries = entries;
                    break;
                } else if (!isArchive && !isDirectory && extension) {
                    detectedEntryType = "executable";
                    matchedPorter = porter;
                    matchedEntries = entries;
                    break;
                }
            } catch (error) {
                console.error(
                    `Failed to get entries for porter ${porter.identifier}:`,
                    error,
                );
            }
        }

        if (!detectedEntryType || !matchedPorter || !matchedEntries) {
            inputError = true;
            return;
        }

        let entryInput: EntryInput;
        if (detectedEntryType === "archive") {
            entryInput = {
                type: "archive",
                archive_path: input,
                password: null,
                selected_path: null,
            };
        } else if (detectedEntryType === "dir") {
            entryInput = {
                type: "dir",
                path: input,
            };
        } else {
            entryInput = {
                type: "executable",
                path: input,
            };
        }

        persistState(
            matchedPorter.identifier,
            entryInput,
            matchedPorter,
            matchedEntries,
        );

        if (
            detectedEntryType === "archive" &&
            matchedEntries.archive.enable_select
        ) {
            goto("/install/preview");
        } else {
            goto("/install/config");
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
                    Provide an input source to automatically detect and install
                </p>
            </Card.Header>
            <Card.Content>
                <div class="flex flex-col gap-6">
                    <div class="flex flex-col gap-3">
                        <div class="flex gap-2">
                            <Input
                                bind:value={input}
                                placeholder="Enter a file or folder path"
                                class="h-12 flex-1 text-base"
                                data-invalid={inputError}
                            />
                            <Button
                                onclick={handlePaste}
                                variant="outline"
                                class="h-12 px-3"
                                title="Paste"
                            >
                                <Clipboard class="size-4" />
                            </Button>
                            <Button
                                onclick={handleClear}
                                variant="outline"
                                class="h-12 px-3"
                                title="Clear"
                            >
                                <X class="size-4" />
                            </Button>
                        </div>
                        <div class="flex gap-3">
                            <Button
                                onclick={selectFile}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                            >
                                <File class="size-4" />
                                Browse Files
                            </Button>
                            <Button
                                onclick={selectFolder}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                            >
                                <FolderOpen class="size-4" />
                                Browse Folders
                            </Button>
                        </div>
                    </div>

                    <div class="flex justify-end pt-2">
                        <Button
                            onclick={handleContinue}
                            disabled={!canContinue}
                            class="h-11 gap-2 px-8 text-base"
                            size="lg"
                        >
                            Continue
                            <ChevronRight class="size-5" />
                        </Button>
                    </div>
                </div>
            </Card.Content>
        </Card.Root>
    </div>
</div>
