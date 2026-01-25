<script lang="ts">
    import { goto } from "$app/navigation";
    import ArchiveSelect from "$lib/components/archive/ArchiveSelect.svelte";
    import { Button } from "$lib/components/ui/button";
    import { File } from "@lucide/svelte";
    import { onMount } from "svelte";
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

    type FilterOption = {
        name: string;
        icon?: typeof File;
        folderOnly: boolean;
        filterExtensions: string[];
    };

    const STORAGE_KEY = "appporter.install.porter";

    let selectedPath: string = $state("");
    let porterState: PorterInstallState | null = $state(null);
    let filters: FilterOption[] = $state([]);
    let selectExtensions: string[] = $state([]);

    onMount(() => {
        const stored = readState();
        if (!stored) {
            goto("/install/home");
            return;
        }
        if (stored.entryInput.type !== "archive") {
            goto("/install/config");
            return;
        }

        porterState = stored;
        const entry = stored.entries.archive;
        if (entry.filter_extensions.length > 0) {
            filters = entry.filter_extensions.map((ext) => ({
                name: `.${ext}`,
                icon: File,
                folderOnly: entry.folder_only,
                filterExtensions: [ext],
            }));
        }
        selectExtensions = entry.folder_only ? ["#"] : entry.select_extensions;
        if (stored.entryInput.type === "archive") {
            selectedPath = stored.entryInput.selected_path ?? "";
        }
    });

    function readState(): PorterInstallState | null {
        const raw = sessionStorage.getItem(STORAGE_KEY);
        if (!raw) {
            return null;
        }
        try {
            return JSON.parse(raw) as PorterInstallState;
        } catch {
            return null;
        }
    }

    function persistState(nextState: PorterInstallState) {
        sessionStorage.setItem(STORAGE_KEY, JSON.stringify(nextState));
    }

    function handleBack() {
        goto("/install/home");
    }

    function handleSelect() {
        if (!porterState || porterState.entryInput.type !== "archive") {
            return;
        }
        const nextState: PorterInstallState = {
            ...porterState,
            entryInput: {
                ...porterState.entryInput,
                selected_path: selectedPath || null,
            },
        };
        persistState(nextState);
        goto("/install/config");
    }
</script>

<div class="flex h-full flex-col">
    <div class="min-h-0 flex-1">
        {#if porterState && porterState.entryInput.type === "archive"}
            <ArchiveSelect
                path={porterState.entryInput.archive_path}
                filterOptions={filters}
                {selectExtensions}
                bind:selectedPath
            />
        {/if}
    </div>

    <div class="px-4 pb-4">
        <div class="flex justify-between gap-2">
            <Button variant="outline" onclick={handleBack} class="h-8 text-sm"
                >Back</Button
            >

            <div class="flex gap-2">
                <Button
                    variant="default"
                    disabled={!selectedPath}
                    onclick={handleSelect}
                    class="h-8 text-sm"
                >
                    <File class="mr-2 size-4" />
                    Continue
                </Button>
            </div>
        </div>
    </div>
</div>
