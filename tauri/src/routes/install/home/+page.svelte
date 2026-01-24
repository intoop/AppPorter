<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import * as Select from "$lib/components/ui/select";
    import {
        AppWindow,
        ChevronRight,
        Clipboard,
        File,
        Folder,
        FolderOpen,
        Package,
        X,
    } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import { onMount } from "svelte";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";
    import { commands } from "$lib/bindings";
    import type { Entries, EntryInput } from "$lib/bindings";

    type PorterMetadata = {
        identifier: string;
        name: string;
        icon: string | null;
        version: string;
        author: string;
        description: string;
    };

    type EntryType = "archive" | "dir" | "executable";

    type JsonValue =
        | null
        | boolean
        | number
        | string
        | JsonValue[]
        | Partial<{ [key in string]: JsonValue }>;

    type PorterInstallState = {
        porterIdentifier: string;
        entryType: EntryType;
        entryInput: EntryInput;
        metadata: PorterMetadata;
        entries: Entries;
        configValues?: Record<string, JsonValue>;
    };

    const STORAGE_KEY = "appporter.install.porter";

    let loading = $state(false);
    let loadError = $state<string | null>(null);
    let porters = $state<PorterMetadata[]>([]);
    let selectedPorterIdentifier = $state("");
    let entries = $state<Entries | null>(null);

    let entryType = $state<EntryType>("archive");
    let input = $state("");
    let inputError = $state(false);
    let porterError = $state(false);
    let entriesLoading = $state(false);

    const selectedPorter = $derived(
        porters.find((p) => p.identifier === selectedPorterIdentifier) ?? null,
    );

    const currentEntry = $derived(
        !entries
            ? null
            : entryType === "archive"
              ? entries.archive
              : entryType === "dir"
                ? entries.dir
                : null,
    );

    const canBrowseFiles = $derived(
        entryType === "dir"
            ? currentEntry
                ? !currentEntry.folder_only
                : false
            : true,
    );

    const canBrowseFolders = $derived(entryType === "dir");

    const canContinue = $derived(
        Boolean(selectedPorterIdentifier) && Boolean(input) && !entriesLoading,
    );

    onMount(() => {
        loadPorters();
        restoreState();
    });

    async function loadPorters() {
        loading = true;
        loadError = null;
        try {
            porters = await commands.getAllPorterMetadata();
        } catch (error) {
            console.error(error);
            loadError = "Failed to load porters";
            porters = [];
        } finally {
            loading = false;
        }
    }

    async function loadEntries(porterIdentifier: string) {
        entriesLoading = true;
        try {
            console.log(porterIdentifier);
            entries = await commands.getPorterEntries(porterIdentifier);
        } catch (error) {
            console.error(error);
            entries = null;
        } finally {
            entriesLoading = false;
        }
    }

    $effect(() => {
        if (selectedPorterIdentifier) {
            void loadEntries(selectedPorterIdentifier);
        } else {
            entries = null;
        }
    });

    function restoreState() {
        const raw = sessionStorage.getItem(STORAGE_KEY);
        if (!raw) {
            return;
        }
        try {
            const state = JSON.parse(raw) as PorterInstallState;
            selectedPorterIdentifier = state.porterIdentifier;
            entryType = state.entryType;
            if (state.entryInput.type === "archive") {
                input = state.entryInput.archive_path;
            } else if (state.entryInput.type === "dir") {
                input = state.entryInput.path;
            } else {
                input = state.entryInput.path;
            }
        } catch {
            selectedPorterIdentifier = "";
            entryType = "archive";
            input = "";
        }
    }

    function persistState(entryInput: EntryInput) {
        if (!selectedPorter || !entries) {
            return;
        }
        const state: PorterInstallState = {
            porterIdentifier: selectedPorter.identifier,
            entryType,
            entryInput,
            metadata: selectedPorter,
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

    function buildFilters(extensions: string[], name: string) {
        const normalized = extensions.length > 0 ? extensions : ["*"];
        return [{ name, extensions: normalized }];
    }

    async function selectFolder() {
        if (!canBrowseFolders) {
            return;
        }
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
        if (!canBrowseFiles) {
            return;
        }
        const entry = currentEntry;
        const filters = entry
            ? buildFilters(entry.filter_extensions, "Supported Files")
            : [{ name: "All Files", extensions: ["*"] }];

        const selected = await open({
            multiple: false,
            directory: false,
            filters,
        });
        if (selected) {
            input = selected;
            inputError = false;
        }
    }

    async function handleContinue() {
        inputError = false;
        porterError = false;

        if (!selectedPorterIdentifier) {
            porterError = true;
            return;
        }

        if (!input) {
            inputError = true;
            return;
        }

        if (!entries || !selectedPorter) {
            return;
        }

        let entryInput: EntryInput;
        if (entryType === "archive") {
            entryInput = {
                type: "archive",
                archive_path: input,
                password: null,
                selected_path: null,
            };
        } else if (entryType === "dir") {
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

        persistState(entryInput);

        if (entryType === "archive" && entries.archive.enable_select) {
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
                    Choose a porter and provide an input source to begin
                </p>
            </Card.Header>
            <Card.Content>
                <div class="flex flex-col gap-6">
                    <div class="flex flex-col gap-4">
                        <div class="flex items-center gap-4">
                            <div class="flex w-40 items-center gap-2">
                                <Package class="size-4" />
                                <span class="text-sm font-medium">Porter</span>
                            </div>
                            <div class="flex-1">
                                <Select.Root
                                    bind:value={selectedPorterIdentifier}
                                    type="single"
                                >
                                    <Select.Trigger class="w-full">
                                        {selectedPorter?.name ||
                                            "Select a porter"}
                                    </Select.Trigger>
                                    <Select.Content>
                                        {#if loading}
                                            <Select.Item
                                                value=""
                                                label="Loading..."
                                            />
                                        {:else if loadError}
                                            <Select.Item
                                                value=""
                                                label={loadError}
                                            />
                                        {:else}
                                            {#each porters as porter (porter.identifier)}
                                                <Select.Item
                                                    value={porter.identifier}
                                                    label={porter.name}
                                                >
                                                    {porter.name}
                                                </Select.Item>
                                            {/each}
                                        {/if}
                                    </Select.Content>
                                </Select.Root>
                                {#if porterError}
                                    <p class="text-destructive mt-2 text-xs">
                                        Please select a porter
                                    </p>
                                {/if}
                            </div>
                        </div>

                        <div class="flex items-center gap-4">
                            <div class="flex w-40 items-center gap-2">
                                <Folder class="size-4" />
                                <span class="text-sm font-medium">Entry</span>
                            </div>
                            <div class="flex flex-1 gap-2">
                                <Button
                                    variant={entryType === "archive"
                                        ? "default"
                                        : "outline"}
                                    class="flex-1 gap-2"
                                    onclick={() => (entryType = "archive")}
                                    disabled={!entries || entriesLoading}
                                >
                                    <FolderOpen class="size-4" />
                                    Archive
                                </Button>
                                <Button
                                    variant={entryType === "dir"
                                        ? "default"
                                        : "outline"}
                                    class="flex-1 gap-2"
                                    onclick={() => (entryType = "dir")}
                                    disabled={!entries || entriesLoading}
                                >
                                    <Folder class="size-4" />
                                    Folder
                                </Button>
                                <Button
                                    variant={entryType === "executable"
                                        ? "default"
                                        : "outline"}
                                    class="flex-1 gap-2"
                                    onclick={() => (entryType = "executable")}
                                    disabled={!entries || entriesLoading}
                                >
                                    <AppWindow class="size-4" />
                                    Executable
                                </Button>
                            </div>
                        </div>
                    </div>

                    <div class="flex flex-col gap-3">
                        <div class="flex gap-2">
                            <Input
                                bind:value={input}
                                placeholder="Enter a file or folder path"
                                class="h-12 flex-1 text-base"
                                data-invalid={inputError}
                                disabled={entriesLoading}
                            />
                            <Button
                                onclick={handlePaste}
                                variant="outline"
                                class="h-12 px-3"
                                title="Paste"
                                disabled={entriesLoading}
                            >
                                <Clipboard class="size-4" />
                            </Button>
                            <Button
                                onclick={handleClear}
                                variant="outline"
                                class="h-12 px-3"
                                title="Clear"
                                disabled={entriesLoading}
                            >
                                <X class="size-4" />
                            </Button>
                        </div>
                        <div class="flex gap-3">
                            <Button
                                onclick={selectFile}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                                disabled={!canBrowseFiles || entriesLoading}
                            >
                                <File class="size-4" />
                                Browse Files
                            </Button>
                            <Button
                                onclick={selectFolder}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                                disabled={!canBrowseFolders || entriesLoading}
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
