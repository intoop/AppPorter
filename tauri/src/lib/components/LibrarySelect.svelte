<script lang="ts">
    import { commands, type Disk } from "$lib/bindings";
    import { Button } from "$lib/components/ui/button";
    import * as Drawer from "$lib/components/ui/drawer/index.js";
    import { HardDrive } from "@lucide/svelte";
    import { onMount } from "svelte";

    interface Props {
        open: boolean;
        selectedLibrary: string;
    }

    let { open = $bindable(false), selectedLibrary = $bindable() }: Props =
        $props();

    let disks = $state<Disk[]>([]);
    let selectedDisk = $state<Disk | null>(null);
    let loading = $state(false);

    async function loadDisks() {
        try {
            loading = true;
            const result = await commands.getDiskList();
            disks = result;
        } catch (error) {
            console.error("Failed to load disks:", error);
        } finally {
            loading = false;
        }
    }

    function handleSelect() {
        if (selectedDisk) {
            selectedLibrary = formatLibraryPath(selectedDisk.mount_point);
            open = false;
        }
    }

    function handleCancel() {
        selectedDisk = null;
        open = false;
    }

    function formatSize(bytes: bigint): string {
        const units = ["B", "KB", "MB", "GB", "TB"];
        let size = Number(bytes);
        let unitIndex = 0;

        while (size >= 1024 && unitIndex < units.length - 1) {
            size /= 1024;
            unitIndex++;
        }

        return `${size.toFixed(1)} ${units[unitIndex]}`;
    }

    function formatLibraryPath(mountPoint: string): string {
        return `${mountPoint}UniPorter-Library`;
    }

    function findDiskByLibraryPath(libraryPath: string): Disk | null {
        if (!libraryPath) return null;

        return (
            disks.find((disk) => {
                const expectedPath = formatLibraryPath(disk.mount_point);
                return expectedPath === libraryPath;
            }) || null
        );
    }

    onMount(() => {
        loadDisks();
    });

    $effect(() => {
        if (disks.length > 0 && selectedLibrary && !selectedDisk) {
            selectedDisk = findDiskByLibraryPath(selectedLibrary);
        }
    });
</script>

<Drawer.Root bind:open>
    <Drawer.Content class="h-full">
        <div class="flex h-[95%] flex-col">
            <Drawer.Header>
                <Drawer.Title class="flex items-center gap-2">
                    <HardDrive class="size-4" />
                    Select Library Location
                </Drawer.Title>
                <Drawer.Description
                    >Choose a location for your library</Drawer.Description
                >
            </Drawer.Header>

            <div class="flex-1 overflow-y-auto px-4">
                {#if loading}
                    <div class="flex h-full items-center justify-center">
                        <div class="text-muted-foreground">
                            Loading locations...
                        </div>
                    </div>
                {:else if disks.length === 0}
                    <div class="flex h-full items-center justify-center">
                        <div class="text-muted-foreground">
                            No locations found
                        </div>
                    </div>
                {:else}
                    <div class="space-y-2 pb-4">
                        {#each disks as disk (disk.mount_point)}
                            <button
                                class="hover:bg-muted w-full rounded-lg border p-4 text-left transition-colors {selectedDisk ===
                                disk
                                    ? 'border-primary bg-muted'
                                    : 'border-border'}"
                                onclick={() => (selectedDisk = disk)}
                            >
                                <div class="flex items-center gap-3">
                                    <HardDrive
                                        class="text-muted-foreground size-5"
                                    />
                                    <div class="flex-1">
                                        <div class="flex items-center gap-2">
                                            <span class="font-medium"
                                                >{formatLibraryPath(
                                                    disk.mount_point,
                                                )}</span
                                            >
                                            {#if disk.removable}
                                                <span
                                                    class="rounded bg-orange-100 px-2 py-0.5 text-xs text-orange-800 dark:bg-orange-900 dark:text-orange-200"
                                                >
                                                    Removable
                                                </span>
                                            {/if}
                                        </div>
                                        <div
                                            class="text-muted-foreground mt-1 text-sm"
                                        >
                                            {disk.file_system} • {disk.disk_type}
                                        </div>
                                        <div
                                            class="text-muted-foreground mt-1 text-sm"
                                        >
                                            {formatSize(disk.available_space)} free
                                            of {formatSize(disk.total_space)}
                                        </div>
                                    </div>
                                </div>
                            </button>
                        {/each}
                    </div>
                {/if}
            </div>

            <div class="p-4">
                <div class="flex justify-between gap-2">
                    <Button variant="outline" onclick={handleCancel}
                        >Cancel</Button
                    >
                    <Button disabled={!selectedDisk} onclick={handleSelect}
                        >Select</Button
                    >
                </div>
            </div>
        </div>
    </Drawer.Content>
</Drawer.Root>
