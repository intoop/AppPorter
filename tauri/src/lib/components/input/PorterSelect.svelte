<script lang="ts">
    import type { Porter } from "$lib/bindings";
    import { Button } from "$lib/components/ui/button";
    import * as Dialog from "$lib/components/ui/dialog/index.js";

    type Props = {
        open: boolean;
        porters: Porter[];
        selectedPorterIdentifier: string;
    };

    let {
        open = $bindable(false),
        porters,
        selectedPorterIdentifier = $bindable(""),
    }: Props = $props();

    const selectedPorter = $derived(
        porters.find((porter) => porter.manifest.identifier === selectedPorterIdentifier) ?? null,
    );

    function handleCancel() {
        selectedPorterIdentifier = "";
        open = false;
    }

    function handleConfirm() {
        if (!selectedPorter) return;
        open = false;
    }
</script>

<Dialog.Root bind:open>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Select Porter</Dialog.Title>
            <Dialog.Description>
                Multiple porters can handle this input. Choose one to continue.
            </Dialog.Description>
        </Dialog.Header>

        <div class="max-h-80 space-y-2 overflow-y-auto pr-1">
            {#each porters as porter (porter.manifest.identifier)}
                <button
                    type="button"
                    class="hover:bg-muted w-full rounded-md border p-3 text-left transition-colors {selectedPorterIdentifier ===
                    porter.manifest.identifier
                        ? 'border-primary bg-muted'
                        : 'border-border'}"
                    onclick={() => (selectedPorterIdentifier = porter.manifest.identifier)}
                >
                    <div class="font-medium">{porter.manifest.name}</div>
                    <div class="text-muted-foreground text-xs">
                        {porter.manifest.author} • {porter.manifest.version}
                    </div>
                    <div class="text-muted-foreground mt-1 text-xs">
                        {porter.manifest.identifier}
                    </div>
                    {#if porter.manifest.description}
                        <div class="text-muted-foreground mt-1 text-sm">
                            {porter.manifest.description}
                        </div>
                    {/if}
                </button>
            {/each}
        </div>

        <Dialog.Footer>
            <Button variant="outline" onclick={handleCancel}>Cancel</Button>
            <Button onclick={handleConfirm} disabled={!selectedPorter}>Continue</Button>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
