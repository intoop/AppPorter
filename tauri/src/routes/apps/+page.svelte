<script lang="ts">
    import { onMount } from "svelte";
    import { Button } from "$lib/components/ui/button";
    import { Input } from "$lib/components/ui/input";
    import * as Select from "$lib/components/ui/select";
    import * as Card from "$lib/components/ui/card";
    import {
        AppWindow,
        ArrowDown,
        ArrowUp,
        RefreshCw,
        Search,
    } from "@lucide/svelte";
    import { commands } from "$lib/bindings";

    type AppEntry = {
        id: string;
        name: string;
        icon: string | null;
        publisher: string | null;
        version: string | null;
        timestamp_add: string;
        timestamp_update: string;
    };

    type AppCommands = {
        getAllApps(): Promise<AppEntry[]>;
    };

    const appCommands = commands as unknown as AppCommands;

    let loading = $state(false);
    let items = $state<AppEntry[]>([]);
    let loadError = $state<string | null>(null);

    async function loadApps() {
        loading = true;
        loadError = null;
        try {
            items = await appCommands.getAllApps();
        } catch (error) {
            console.error(error);
            loadError = "Failed to load apps";
            items = [];
        } finally {
            loading = false;
        }
    }

    onMount(() => {
        loadApps();
    });

    type SortOption = "name" | "date" | "publisher";
    let sortKey: SortOption = $state("name");
    let sortOrder = $state(1);
    const sortOptions = [
        { label: "Name", value: "name" },
        { label: "Date", value: "date" },
        { label: "Publisher", value: "publisher" },
    ];
    const sortTriggerContent = $derived(
        sortOptions.find((o) => o.value === sortKey)?.label,
    );

    function getSortValue(item: AppEntry, key: SortOption): string {
        switch (key) {
            case "name":
                return item.name.toLowerCase();
            case "date":
                return item.timestamp_add;
            case "publisher":
                return (item.publisher ?? "").toLowerCase();
        }
    }

    let searchValue = $state("");
    const allItems = $derived(() => {
        const searchLower = searchValue.toLowerCase();
        const filtered = searchValue
            ? items.filter((item) =>
                  [item.name, item.publisher ?? "", item.version ?? ""]
                      .join(" ")
                      .toLowerCase()
                      .includes(searchLower),
              )
            : items;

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
                <Button
                    variant="outline"
                    size="icon"
                    class="size-8"
                    onclick={loadApps}
                    disabled={loading}
                >
                    <RefreshCw class="size-4" />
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
        {:else if loadError}
            <div class="flex flex-1 flex-col items-center justify-center py-8">
                <AppWindow class="text-muted-foreground/30 size-16" />
                <p class="mt-2 text-center">{loadError}</p>
                <Button variant="outline" class="mt-4" onclick={loadApps}>
                    Retry
                </Button>
            </div>
        {:else if allItems().length === 0}
            <div class="flex flex-1 flex-col items-center justify-center py-8">
                <AppWindow class="text-muted-foreground/30 size-16" />
                <p class="mt-2 text-center">No apps found</p>
                <p class="text-muted-foreground text-center text-sm">
                    Install or sync apps to get started
                </p>
            </div>
        {:else}
            <div class="grid gap-4">
                {#each allItems() as item (item.id)}
                    <Card.Root class="w-full p-3">
                        <Card.Content class="p-0">
                            <div class="flex items-center p-2">
                                <div
                                    class="mr-4 flex items-center justify-center"
                                >
                                    <div
                                        class="bg-muted flex size-10 items-center justify-center overflow-hidden rounded-lg"
                                    >
                                        {#if item.icon}
                                            <img
                                                src={item.icon}
                                                class="size-8 object-contain"
                                                alt="App Icon"
                                            />
                                        {:else}
                                            <AppWindow class="size-6" />
                                        {/if}
                                    </div>
                                </div>

                                <div class="min-w-0 flex-1">
                                    <div class="mb-2 flex flex-col">
                                        <span
                                            class="truncate text-sm font-medium"
                                            >{item.name}</span
                                        >
                                        <div
                                            class="text-muted-foreground flex items-center gap-1 text-xs"
                                        >
                                            <span>{item.version ?? ""}</span>
                                            <span>•</span>
                                            <span>{item.publisher ?? ""}</span>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </Card.Content>
                    </Card.Root>
                {/each}
            </div>
        {/if}
    </div>
</div>
