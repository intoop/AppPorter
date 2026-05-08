<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import PorterSelect from "$lib/components/PorterSelect.svelte";
    import { Input } from "$lib/components/ui/input";
    import { ChevronRight, Clipboard, File, FolderOpen, X } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";
    import { commands, type EntryInput, type PorterDto } from "$lib/bindings";
    import { installQueueService, type PorterInstallState } from "$lib/stores/install";

    let input = $state("");
    let inputError = $state("");
    let porterSelectOpen = $state(false);
    let pendingEntryInput = $state<EntryInput | null>(null);
    let matchedPorters = $state<PorterDto[]>([]);
    let selectedPorterIdentifier = $state("");
    let queuedMessage = $state("");
    let detecting = $state(false);

    const canContinue = $derived(Boolean(input.trim()) && !detecting);

    async function handlePaste() {
        const text = await readText();
        if (text) {
            input = text;
            inputError = "";
            queuedMessage = "";
        }
    }

    function handleClear() {
        input = "";
        inputError = "";
        queuedMessage = "";
    }

    async function selectFolder() {
        const selected = await open({
            multiple: false,
            directory: true,
        });
        if (selected) {
            input = selected;
            inputError = "";
            queuedMessage = "";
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
            queuedMessage = "";
        }
    }

    function enqueueInstallSession(session: PorterInstallState) {
        installQueueService.add(session, input.trim());
        queuedMessage = "Session added to the bottom queue.";
        input = "";
    }

    async function handleContinue() {
        inputError = "";
        queuedMessage = "";

        const trimmedInput = input.trim();

        if (!trimmedInput) {
            inputError = "Please enter a valid file or folder path.";
            return;
        }

        try {
            detecting = true;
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
                const porter = porters[0];
                enqueueInstallSession({
                    porterIdentifier: porter.metadata.identifier,
                    entryInput,
                    metadata: porter.metadata,
                    entries: porter.entries,
                });
            } else {
                pendingEntryInput = entryInput;
                matchedPorters = porters;
                selectedPorterIdentifier = "";
                porterSelectOpen = true;
            }
        } catch (error) {
            console.error(error);
            inputError = "Failed to detect installer source. Please try again.";
        } finally {
            detecting = false;
        }
    }

    $effect(() => {
        if (porterSelectOpen || !pendingEntryInput) return;

        if (selectedPorterIdentifier) {
            const porter = matchedPorters.find(
                (p) => p.metadata.identifier === selectedPorterIdentifier,
            );
            if (!porter) return;

            const entryInput = pendingEntryInput;
            pendingEntryInput = null;
            matchedPorters = [];
            selectedPorterIdentifier = "";

            enqueueInstallSession({
                porterIdentifier: porter.metadata.identifier,
                entryInput,
                metadata: porter.metadata,
                entries: porter.entries,
            });
        } else {
            pendingEntryInput = null;
            matchedPorters = [];
        }
    });
</script>

<div class="flex flex-col gap-6">
    <div class="flex flex-col gap-3">
        <div class="flex gap-2">
            <Input
                bind:value={input}
                placeholder="Enter a file or folder path"
                class="h-12 flex-1 text-base"
                data-invalid={Boolean(inputError)}
            />
            <Button onclick={handlePaste} variant="outline" class="h-12 px-3" title="Paste">
                <Clipboard class="size-4" />
            </Button>
            <Button onclick={handleClear} variant="outline" class="h-12 px-3" title="Clear">
                <X class="size-4" />
            </Button>
        </div>
        {#if inputError}
            <p class="text-destructive text-sm">{inputError}</p>
        {/if}
        {#if queuedMessage}
            <p class="text-muted-foreground text-sm">{queuedMessage}</p>
        {/if}
        <div class="flex gap-3">
            <Button onclick={selectFile} variant="outline" class="h-11 flex-1 gap-2">
                <File class="size-4" />
                Browse Files
            </Button>
            <Button onclick={selectFolder} variant="outline" class="h-11 flex-1 gap-2">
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
            {detecting ? "Detecting" : "Continue"}
            <ChevronRight class="size-5" />
        </Button>
    </div>
</div>

<PorterSelect bind:open={porterSelectOpen} bind:selectedPorterIdentifier porters={matchedPorters} />
