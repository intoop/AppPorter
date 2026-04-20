<script lang="ts">
    import type { PorterDto } from "$lib/bindings";
    import { Button } from "$lib/components/ui/button";
    import * as Dialog from "$lib/components/ui/dialog/index.js";

    type Props = {
        open: boolean;
        porters: PorterDto[];
        selectedPorterIdentifier: string;
        onCancel?: () => void;
        onConfirm?: (porter: PorterDto) => void;
    };

    let {
        open = $bindable(false),
        porters,
        selectedPorterIdentifier = $bindable(""),
        onCancel,
        onConfirm,
    }: Props = $props();

    const selectedPorter = $derived(
        porters.find((porter) => porter.metadata.identifier === selectedPorterIdentifier) ?? null,
    );

    function handleCancel() {
        onCancel?.();
    }

    function handleConfirm() {
        if (!selectedPorter) {
            return;
        }
        onConfirm?.(selectedPorter);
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
            {#each porters as porter (porter.metadata.identifier)}
                <button
                    type="button"
                    class="hover:bg-muted w-full rounded-md border p-3 text-left transition-colors {selectedPorterIdentifier ===
                    porter.metadata.identifier
                        ? 'border-primary bg-muted'
                        : 'border-border'}"
                    onclick={() => (selectedPorterIdentifier = porter.metadata.identifier)}
                >
                    <div class="font-medium">{porter.metadata.name}</div>
                    <div class="text-muted-foreground text-xs">
                        {porter.metadata.author} • {porter.metadata.version}
                    </div>
                    <div class="text-muted-foreground mt-1 text-xs">
                        {porter.metadata.identifier}
                    </div>
                    {#if porter.metadata.description}
                        <div class="text-muted-foreground mt-1 text-sm">
                            {porter.metadata.description}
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
