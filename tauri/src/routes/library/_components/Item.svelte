<script lang="ts">
    import * as Card from "$lib/components/ui/card";
    import { AppWindow } from "@lucide/svelte";
    import { createEventDispatcher } from "svelte";
    import ContextMenu from "./ContextMenu.svelte";
    import StatusTag from "./StatusTag.svelte";
    import Validation from "./Validation.svelte";
    import type { LibraryApp } from "$lib/bindings";

    interface Props {
        item: LibraryApp;
    }
    const { item }: Props = $props();

    const dispatch = createEventDispatcher<{
        loadLibrary: void;
    }>();

    const hasExe = $derived(() => item.exe_path !== null);

    let validationOpen = $state(false);
    let contextMenuOpen = $state(false);

    const isValidationError = $derived(() => {
        if (hasExe()) {
            if (
                item.validation_status.files_exist &&
                item.validation_status.registry_exist &&
                item.validation_status.path_entries_exist
            ) {
                return false;
            }
        } else {
            if (
                item.validation_status.files_exist &&
                item.validation_status.path_entries_exist
            ) {
                return false;
            }
        }

        return true;
    });

    function handleStatusClick() {
        if (isValidationError()) {
            validationOpen = true;
        }
    }

    function formatTimestamp() {
        const date = new Date(item.timestamp_add);
        return isNaN(date.getTime()) ? "" : date.toLocaleDateString();
    }
</script>

<Card.Root
    class="w-full p-3 {isValidationError()
        ? 'border-red-500 dark:border-red-900 '
        : ''}"
>
    <Card.Content class="p-0">
        <div
            class="flex items-center p-2"
            role="button"
            tabindex="0"
            oncontextmenu={(e) => {
                e.preventDefault();
                contextMenuOpen = true;
            }}
        >
            <div class="mr-4 flex items-center justify-center">
                <div
                    class="bg-muted flex size-10 items-center justify-center overflow-hidden rounded-lg"
                >
                    {#if item.info.icon}
                        <img
                            src={item.info.icon}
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
                    <span class="truncate text-sm font-medium"
                        >{item.info.name}</span
                    >
                    <div
                        class="text-muted-foreground flex items-center gap-1 text-xs"
                    >
                        <span>{item.info.version || "Unknown Version"}</span>
                    </div>
                </div>

                <div class="flex flex-col gap-1 text-xs">
                    <span class="opacity-75">{formatTimestamp()}</span>
                    {#if item.library_path}
                        <span class="break-all opacity-75"
                            >{item.library_path}</span
                        >
                    {/if}
                </div>
            </div>

            <div class="mr-2 flex items-center gap-2">
                <StatusTag
                    error={isValidationError()}
                    {item}
                    onclick={() => handleStatusClick()}
                />
            </div>

            <ContextMenu
                {item}
                bind:open={contextMenuOpen}
                on:loadLibrary={() => dispatch("loadLibrary")}
            />
        </div>
    </Card.Content>
</Card.Root>

<Validation
    {item}
    bind:open={validationOpen}
    on:loadLibrary={() => dispatch("loadLibrary")}
/>
