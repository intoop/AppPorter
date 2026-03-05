<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import ArchivePreview from "./FileViewer.svelte";
    import { type Component } from "svelte";

    interface FilterOption {
        name: string;
        icon?: Component;
        folderOnly: boolean;
        filterExtensions: string[];
    }

    interface Props {
        path: string;
        filterOptions?: FilterOption[];
        selectExtensions?: string[];
        selectedPath?: string;
    }

    let {
        path,
        filterOptions = [],
        selectExtensions,
        selectedPath = $bindable(""),
    }: Props = $props();

    let activeFilter = $state<string | null>(null);

    const currentFilter = $derived.by(() => {
        if (!activeFilter) return undefined;
        return filterOptions.find((f) => f.name === activeFilter);
    });

    function setActiveFilter(filterName: string | null) {
        activeFilter = filterName;
    }
</script>

<div class="flex h-full min-h-0 flex-col">
    {#if filterOptions.length > 0}
        <div class="m-4 flex flex-wrap gap-2">
            <Button
                variant={activeFilter === null ? "default" : "outline"}
                size="sm"
                onclick={() => setActiveFilter(null)}
            >
                All
            </Button>
            {#each filterOptions as filter (filter.name)}
                <Button
                    variant={activeFilter === filter.name
                        ? "default"
                        : "outline"}
                    size="sm"
                    onclick={() => setActiveFilter(filter.name)}
                >
                    {#if filter.icon}
                        <filter.icon />
                    {/if}
                    {filter.name}
                </Button>
            {/each}
        </div>
    {/if}

    <div class="mx-4 mb-4 h-full min-h-0">
        <ArchivePreview
            {path}
            folderOnly={currentFilter?.folderOnly}
            filterExtensions={currentFilter?.filterExtensions}
            {selectExtensions}
            bind:selectedPath
        />
    </div>
</div>
