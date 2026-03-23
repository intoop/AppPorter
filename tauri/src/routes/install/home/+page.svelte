<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import * as Dialog from "$lib/components/ui/dialog/index.js";
    import { Input } from "$lib/components/ui/input";
    import { ChevronRight, Clipboard, File, FolderOpen, X } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";
    import { commands, type EntryInput, type PorterDto } from "$lib/bindings";
    import { installState } from "$lib/stores/install";

    let input = $state("");
    let inputError = $state("");
    let porterDialogOpen = $state(false);
    let pendingEntryInput = $state<EntryInput | null>(null);
    let matchedPorters = $state<PorterDto[]>([]);
    let selectedPorterIdentifier = $state("");

    const canContinue = $derived(Boolean(input.trim()));

    const selectedPorter = $derived(
        matchedPorters.find((porter) => porter.metadata.identifier === selectedPorterIdentifier) ??
            null,
    );

    async function handlePaste() {
        const text = await readText();
        if (text) {
            input = text;
            inputError = "";
        }
    }

    function handleClear() {
        input = "";
        inputError = "";
    }

    async function selectFolder() {
        const selected = await open({
            multiple: false,
            directory: true,
        });
        if (selected) {
            input = selected;
            inputError = "";
        }
    }

    async function selectFile() {
        const selected = await open({
            multiple: false,
            directory: false,
            filters: [{ name: "All Files", extensions: ["*"] }],
        });
        if (selected) {
            input = selected;
            inputError = "";
        }
    }

    async function handleContinue() {
        inputError = "";

        const trimmedInput = input.trim();

        if (!trimmedInput) {
            inputError = "Please enter a valid file or folder path.";
            return;
        }

        try {
            const entryInput = await commands.getEntryInput(trimmedInput);
            if (!entryInput) {
                inputError = "Unable to parse the input source.";
                return;
            }
            const porters = await commands.getMatchingPorters(entryInput);
            if (!porters || porters.length === 0) {
                inputError = "No compatible porter found for this input.";
                return;
            }

            pendingEntryInput = entryInput;
            selectedPorterIdentifier = porters[0].metadata.identifier;
            porterDialogOpen = true;
            matchedPorters = [...porters];
        } catch (error) {
            console.error(error);
            inputError = "Failed to detect installer source. Please try again.";
        }
    }

    function handlePorterDialogCancel() {
        porterDialogOpen = false;
        pendingEntryInput = null;
        matchedPorters = [];
        selectedPorterIdentifier = "";
    }

    function handlePorterConfirm() {
        if (!pendingEntryInput) {
            inputError = "Missing entry input. Please try again.";
            porterDialogOpen = false;
            return;
        }

        const matched = selectedPorter;
        if (!matched) {
            inputError = "Please select a porter.";
            return;
        }

        installState.set({
            porterIdentifier: matched.metadata.identifier,
            entryInput: pendingEntryInput,
            metadata: matched.metadata,
            entries: matched.entries,
        });

        handlePorterDialogCancel();
        goto("/install/config");
    }
</script>

<div class="flex h-full flex-col items-center justify-center overflow-y-auto p-8">
    <div class="flex w-full max-w-4xl flex-col gap-6">
        <Card.Root>
            <Card.Header class="space-y-2 pb-6">
                <Card.Title class="text-2xl font-bold">Install Application</Card.Title>
                <p class="text-muted-foreground text-sm">
                    Provide an input source to automatically detect and install
                </p>
            </Card.Header>
            <Card.Content>
                <div class="flex flex-col gap-6">
                    <div class="flex flex-col gap-3">
                        <div class="flex gap-2">
                            <Input
                                bind:value={input}
                                placeholder="Enter a file or folder path"
                                class="h-12 flex-1 text-base"
                                data-invalid={Boolean(inputError)}
                            />
                            <Button
                                onclick={handlePaste}
                                variant="outline"
                                class="h-12 px-3"
                                title="Paste"
                            >
                                <Clipboard class="size-4" />
                            </Button>
                            <Button
                                onclick={handleClear}
                                variant="outline"
                                class="h-12 px-3"
                                title="Clear"
                            >
                                <X class="size-4" />
                            </Button>
                        </div>
                        {#if inputError}
                            <p class="text-destructive text-sm">{inputError}</p>
                        {/if}
                        <div class="flex gap-3">
                            <Button
                                onclick={selectFile}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                            >
                                <File class="size-4" />
                                Browse Files
                            </Button>
                            <Button
                                onclick={selectFolder}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                            >
                                <FolderOpen class="size-4" />
                                Browse Folders
                            </Button>
                        </div>
                    </div>

                    <div class="flex justify-end pt-2">
                        <Button
                            onclick={handleContinue}
                            disabled={!canContinue}
                            class="h-11 gap-2 px-8 text-base"
                            size="lg"
                        >
                            Continue
                            <ChevronRight class="size-5" />
                        </Button>
                    </div>
                </div>
            </Card.Content>
        </Card.Root>
    </div>
</div>

<Dialog.Root bind:open={porterDialogOpen}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Select Porter</Dialog.Title>
            <Dialog.Description>
                Multiple porters can handle this input. Choose one to continue.
            </Dialog.Description>
        </Dialog.Header>

        <div class="max-h-80 space-y-2 overflow-y-auto pr-1">
            {#each matchedPorters as porter (porter.metadata.identifier)}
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
            <Button variant="outline" onclick={handlePorterDialogCancel}>Cancel</Button>
            <Button onclick={handlePorterConfirm} disabled={!selectedPorter}>Continue</Button>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
