<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import PorterSelect from "$lib/components/PorterSelect.svelte";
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

            if (porters.length === 1) {
                installState.set({
                    porterIdentifier: porters[0].metadata.identifier,
                    entryInput,
                    metadata: porters[0].metadata,
                    entries: porters[0].entries,
                });
                goto("/install/config");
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

    function handlePorterConfirm(matched: PorterDto) {
        if (!pendingEntryInput) {
            inputError = "Missing entry input. Please try again.";
            porterDialogOpen = false;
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

<PorterSelect
    bind:open={porterDialogOpen}
    bind:selectedPorterIdentifier
    porters={matchedPorters}
    onCancel={handlePorterDialogCancel}
    onConfirm={handlePorterConfirm}
/>
