<script lang="ts">
    import { onMount } from "svelte";
    import { SvelteSet } from "svelte/reactivity";
    import { Button } from "$lib/components/ui/button";
    import { Input } from "$lib/components/ui/input";
    import * as Select from "$lib/components/ui/select";
    import * as Card from "$lib/components/ui/card";
    import {
        ArrowDown,
        ArrowUp,
        Package,
        RefreshCw,
        Search,
    } from "@lucide/svelte";
    import { commands } from "$lib/bindings";

    type PorterMetadata = {
        identifier: string;
        name: string;
        icon: string | null;
        version: string;
        author: string;
        description: string;
    };

    let loading = $state(false);
    let items = $state<PorterMetadata[]>([]);
    let loadError = $state<string | null>(null);

    type PorterCommands = {
        getAllPorterMetadata(): Promise<PorterMetadata[]>;
        planPorterInstall(porterIdentifier: string): Promise<null>;
    };

    const porterCommands = commands as unknown as PorterCommands;

    async function loadPorters() {
        loading = true;
        loadError = null;
        try {
            items = await porterCommands.getAllPorterMetadata();
        } catch (error) {
            console.error(error);
            loadError = "Failed to load porters";
            items = [];
        } finally {
            loading = false;
        }
    }

    onMount(() => {
        loadPorters();
    });

    type SortOption = "name" | "version" | "author";
    let sortKey: SortOption = $state("name");
    let sortOrder = $state(1);
    const sortOptions = [
        { label: "Name", value: "name" },
        { label: "Version", value: "version" },
        { label: "Author", value: "author" },
    ];
    const sortTriggerContent = $derived(
        sortOptions.find((o) => o.value === sortKey)?.label,
    );

    function getSortValue(item: PorterMetadata, key: SortOption): string {
        switch (key) {
            case "name":
                return item.name.toLowerCase();
            case "version":
                return item.version.toLowerCase();
            case "author":
                return item.author.toLowerCase();
        }
    }

    let searchValue = $state("");
    const allItems = $derived(() => {
        const searchLower = searchValue.toLowerCase();
        const filtered = searchValue
            ? items.filter((item) =>
                  [item.name, item.description, item.author]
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

    let installing = new SvelteSet<string>();

    function setInstalling(name: string, value: boolean) {
        if (value) {
            installing.add(name);
        } else {
            installing.delete(name);
        }
    }

    async function installPorter(identifier: string) {
        if (installing.has(identifier)) {
            return;
        }
        setInstalling(identifier, true);
        try {
            await porterCommands.planPorterInstall(identifier);
        } catch (error) {
            console.error(error);
        } finally {
            setInstalling(identifier, false);
        }
    }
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
                    onclick={loadPorters}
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
                <Package class="text-muted-foreground/30 size-16" />
                <p class="mt-2 text-center">{loadError}</p>
                <Button variant="outline" class="mt-4" onclick={loadPorters}>
                    Retry
                </Button>
            </div>
        {:else if allItems().length === 0}
            <div class="flex flex-1 flex-col items-center justify-center py-8">
                <Package class="text-muted-foreground/30 size-16" />
                <p class="mt-2 text-center">No porters found</p>
                <p class="text-muted-foreground text-center text-sm">
                    Add or sync porters to get started
                </p>
            </div>
        {:else}
            <div class="grid gap-4">
                {#each allItems() as item (item.identifier)}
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
                                                alt="Porter Icon"
                                            />
                                        {:else}
                                            <Package class="size-6" />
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
                                            <span>{item.version}</span>
                                            <span>•</span>
                                            <span>{item.author}</span>
                                        </div>
                                    </div>

                                    <div
                                        class="text-muted-foreground line-clamp-2 text-xs"
                                    >
                                        {item.description}
                                    </div>
                                </div>

                                <div class="ml-4 flex items-center gap-2">
                                    <Button
                                        size="sm"
                                        onclick={() =>
                                            installPorter(item.identifier)}
                                        disabled={installing.has(
                                            item.identifier,
                                        )}
                                    >
                                        {#if installing.has(item.identifier)}
                                            <RefreshCw
                                                class="mr-2 size-3 animate-spin"
                                            />
                                            Installing
                                        {:else}
                                            Install
                                        {/if}
                                    </Button>
                                </div>
                            </div>
                        </Card.Content>
                    </Card.Root>
                {/each}
            </div>
        {/if}
    </div>
</div>
