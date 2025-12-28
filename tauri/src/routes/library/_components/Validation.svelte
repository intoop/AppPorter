<script lang="ts">
    import { commands, type LibraryApp } from "$lib/bindings";
    import { Button } from "$lib/components/ui/button";
    import * as Dialog from "$lib/components/ui/dialog/index.js";
    import { Check, X } from "@lucide/svelte";
    import { createEventDispatcher } from "svelte";

    interface Props {
        item: LibraryApp;
        open: boolean;
    }
    let { item, open = $bindable(false) }: Props = $props();

    const hasExe = $derived(() => item.exe_path !== null);

    const dispatch = createEventDispatcher<{ loadLibrary: void }>();

    async function handleValidationAction(
        action: "reinstall" | "repair" | "uninstall",
    ) {
        switch (action) {
            case "uninstall":
                // TODO: Handle uninstall through store
                break;
            case "reinstall":
                // TODO: Handle reinstall through store
                break;
            case "repair":
                await commands.repairId(item.id);
                dispatch("loadLibrary");
        }
        open = false;
    }

    function getActionType() {
        if (!item.validation_status.files_exist) {
            return "reinstall";
        }
        return "repair";
    }
</script>

<Dialog.Root bind:open>
    <Dialog.Content class="max-w-lg">
        <Dialog.Header>
            <Dialog.Title>Validation Error</Dialog.Title>
        </Dialog.Header>
        {#if item}
            <div class="flex flex-col gap-4">
                <div>
                    There is an issue with {item.info.name}
                </div>
                <div class="space-y-2">
                    <div class="flex items-center justify-between rounded p-2">
                        <span>File Exist</span>
                        {#if item.validation_status.files_exist}
                            <Check class="size-4 text-green-500" />
                        {:else}
                            <X class="size-4 text-red-500" />
                        {/if}
                    </div>
                    {#if hasExe() && item.config.registry_key}
                        <div
                            class="flex items-center justify-between rounded p-2"
                        >
                            <span>Registry Exist</span>
                            {#if item.validation_status.registry_exist}
                                <Check class="size-4 text-green-500" />
                            {:else}
                                <X class="size-4 text-red-500" />
                            {/if}
                        </div>
                    {/if}
                    {#if item.config.path_entries}
                        <div
                            class="flex items-center justify-between rounded p-2"
                        >
                            <span>Path Entries Exist</span>
                            {#if item.validation_status.path_entries_exist}
                                <Check class="size-4 text-green-500" />
                            {:else}
                                <X class="size-4 text-red-500" />
                            {/if}
                        </div>
                    {/if}
                </div>
                <div class="flex justify-end gap-2">
                    <Button
                        variant="destructive"
                        onclick={() => handleValidationAction("uninstall")}
                    >
                        Uninstall
                    </Button>
                    <Button
                        onclick={() => handleValidationAction(getActionType())}
                    >
                        {getActionType() === "reinstall"
                            ? "Reinstall"
                            : "Repair"}
                    </Button>
                </div>
            </div>
        {/if}
    </Dialog.Content>
</Dialog.Root>
