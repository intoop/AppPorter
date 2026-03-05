<script lang="ts">
    import { goto } from "$app/navigation";
    import ArchiveSelect from "$lib/components/viewer/ArchiveSelect.svelte";
    import { Button } from "$lib/components/ui/button";
    import { File } from "@lucide/svelte";
    import { onMount } from "svelte";
    import { installState, type PorterInstallState } from "$lib/stores/install";

    type FilterOption = {
        name: string;
        icon?: typeof File;
        folderOnly: boolean;
        filterExtensions: string[];
    };

    let selectedPath: string = $state("");
    let porterState: PorterInstallState | null = $state(null);

    const normalizedExtensions = $derived.by(() => {
        const fileEntry = porterState?.entries.file;
        if (!fileEntry) {
            return [];
        }

        return fileEntry.supported_extensions
            .map((ext) => ext.toLowerCase().replace(/^\./, ""))
            .filter((ext, index, list) => ext && list.indexOf(ext) === index);
    });

    const filters = $derived<FilterOption[]>(
        normalizedExtensions.map((ext) => ({
            name: `.${ext}`,
            icon: File,
            folderOnly: false,
            filterExtensions: [ext],
        })),
    );

    const selectExtensions = $derived(
        normalizedExtensions.length > 0 ? normalizedExtensions : ["*"],
    );

    onMount(() => {
        const stored = $installState;
        if (!stored) {
            goto("/install/home");
            return;
        }

        if (
            stored.entryInput.type !== "archive" &&
            stored.entryInput.type !== "dir"
        ) {
            goto("/install/config");
            return;
        }

        porterState = stored;
        selectedPath = stored.entryInput.relative_path;
    });

    function handleBack() {
        goto("/install/home");
    }

    function handleSelect() {
        if (
            !porterState ||
            (porterState.entryInput.type !== "archive" &&
                porterState.entryInput.type !== "dir")
        ) {
            return;
        }
        installState.set({
            ...porterState,
            entryInput: {
                ...porterState.entryInput,
                relative_path: selectedPath,
            },
        });
        goto("/install/config");
    }
</script>

<div class="flex h-full flex-col">
    <div class="min-h-0 flex-1">
        {#if porterState && (porterState.entryInput.type === "archive" || porterState.entryInput.type === "dir")}
            <ArchiveSelect
                path={porterState.entryInput.type === "archive"
                    ? porterState.entryInput.archive_path
                    : porterState.entryInput.dir_path}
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
