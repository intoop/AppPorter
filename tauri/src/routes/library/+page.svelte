<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import { Input } from "$lib/components/ui/input";
    import * as Select from "$lib/components/ui/select";
    import { library } from "$lib/stores/library";
    import {
        AppWindow,
        ArrowDown,
        ArrowUp,
        RefreshCw,
        Search,
    } from "@lucide/svelte";
    import { onMount } from "svelte";
    import { get } from "svelte/store";
    import ItemComponent from "./_components/Item.svelte";
    import type { LibraryApp } from "$lib/bindings";

    let loading = $state(false);

    async function loadLibrary() {
        loading = true;
        await library.load();
        loading = false;
    }

    onMount(() => {
        loadLibrary();
    });

    let sortKey: sortOptions = $state("name");
    let sortOrder = $state(1);
    type sortOptions = "name" | "date";
    const sortOptions = [
        { label: "Name", value: "name" },
        { label: "Date", value: "date" },
    ];
    const sortTriggerContent = $derived(
        sortOptions.find((o) => o.value === sortKey)?.label,
    );
    function getSortValue(item: LibraryApp, key: sortOptions): string {
        switch (key) {
            case "name":
                return item.info.name.toLowerCase();
            case "date":
                return item.timestamp_add;
        }
    }

    let searchValue = $state("");
    const allItems = $derived(() => {
        const searchLower = searchValue.toLowerCase();
        const filtered = searchValue
            ? get(library).filter((item) =>
                  item.info.name.toLowerCase().includes(searchLower),
              )
            : get(library);

        return filtered.sort((a, b) => {
            const valueA = getSortValue(a, sortKey);
            const valueB = getSortValue(b, sortKey);
            return sortOrder * valueA.localeCompare(valueB);
        });
    });
</script>

<div class="flex h-full flex-col overflow-auto p-4">
    <div class="mb-4 flex size-full flex-col">
        <div class="mb-4 flex items-center justify-between gap-4">
            <div class="flex items-center gap-2">
                <Select.Root bind:value={sortKey} type="single">
                    <Select.Trigger class="w-40 text-sm">
                        {sortTriggerContent}
                    </Select.Trigger>
                    <Select.Content>
                        {#each sortOptions as option (option.value)}
                            <Select.Item
                                value={option.value}
                                label={option.label}
                            >
                                {option.label}
                            </Select.Item>
                        {/each}
                    </Select.Content>
                </Select.Root>
                <Button
                    variant="outline"
                    size="icon"
                    class="size-8"
                    onclick={() => (sortOrder = sortOrder * -1)}
                >
                    {#if sortOrder === 1}
                        <ArrowDown class="size-4" />
                    {:else}
                        <ArrowUp class="size-4" />
                    {/if}
                </Button>
            </div>

            <div class="relative">
                <Search
                    class="text-muted-foreground absolute top-1/2 left-3 size-4 -translate-y-1/2"
                />
                <Input
                    bind:value={searchValue}
                    placeholder="Search"
                    class="h-8 pl-9 text-sm"
                />
            </div>
        </div>

        {#if loading}
            <div class="flex justify-center p-8">
                <div class="text-center">
                    <RefreshCw
                        class="text-muted-foreground mx-auto size-8 animate-spin"
                    />
                    <p class="text-muted-foreground mt-2 text-sm">Loading...</p>
                </div>
            </div>
        {:else if allItems().length === 0}
            <div class="flex flex-1 flex-col items-center justify-center py-8">
                <AppWindow class="text-muted-foreground/30 size-16" />
                <p class="mt-2 text-center">No apps found</p>
                <p class="text-muted-foreground text-center text-sm">
                    Install your first app to get started
                </p>
            </div>
        {:else}
            <div class="grid gap-4">
                {#each allItems() as item (item.id)}
                    <ItemComponent {item} on:loadLibrary={loadLibrary} />
                {/each}
            </div>
        {/if}
    </div>
</div>
