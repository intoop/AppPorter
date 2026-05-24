<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import PorterSelect from "$lib/components/select/PorterSelect.svelte";
    import * as InputGroup from "$lib/components/ui/input-group";
    import { ChevronRight, Clipboard, File, FolderOpen, X } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";
    import { commands, type EntryInput, type Porter, type InstallDraft } from "$lib/bindings";
    import { openInstallConfig } from "$lib/stores/operation";

    let input = $state("");
    let inputError = $state("");
    let porterSelectOpen = $state(false);
    let pendingEntryInput = $state<EntryInput | null>(null);
    let matchedPorters = $state<Porter[]>([]);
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
                const porter = porters[0];
                const draft: InstallDraft = {
                    porter,
                    entryInput,
                    configResult: null,
                };
                openInstallConfig(draft);
            } else {
                pendingEntryInput = entryInput;
                matchedPorters = porters;
                selectedPorterIdentifier = "";
                porterSelectOpen = true;
            }
        } catch (error) {
            console.error(error);
            inputError = "Failed to detect installer source. Please try again.";
        }
    }

    $effect(() => {
        if (porterSelectOpen || !pendingEntryInput) return;

        if (selectedPorterIdentifier) {
            const porter = matchedPorters.find((p) => p.identifier === selectedPorterIdentifier);
            if (!porter) return;

            const entryInput = pendingEntryInput;
            pendingEntryInput = null;
            matchedPorters = [];
            selectedPorterIdentifier = "";

            const draft = {
                porter,
                entryInput,
                configResult: null,
            } satisfies InstallDraft;
            openInstallConfig(draft);
        } else {
            pendingEntryInput = null;
            matchedPorters = [];
        }
    });
</script>

<div class="flex flex-col gap-6">
    <div class="flex flex-col gap-3">
        <InputGroup.Root class="h-12">
            <InputGroup.Input
                bind:value={input}
                placeholder="Enter a file or folder path"
                class="text-base"
                aria-invalid={Boolean(inputError)}
            />
            <InputGroup.Addon align="inline-end">
                <InputGroup.Button
                    onclick={handlePaste}
                    variant="ghost"
                    size="icon-sm"
                    title="Paste"
                    aria-label="Paste"
                >
                    <Clipboard class="size-4" />
                </InputGroup.Button>
                <InputGroup.Button
                    onclick={handleClear}
                    variant="ghost"
                    size="icon-sm"
                    title="Clear"
                    aria-label="Clear"
                >
                    <X class="size-4" />
                </InputGroup.Button>
            </InputGroup.Addon>
        </InputGroup.Root>
        {#if inputError}
            <p class="text-destructive text-sm">{inputError}</p>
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
            Continue
            <ChevronRight class="size-5" />
        </Button>
    </div>
</div>

<PorterSelect bind:open={porterSelectOpen} bind:selectedPorterIdentifier porters={matchedPorters} />
