<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import PorterSelect from "$lib/components/input/PorterSelect.svelte";
    import PathInput from "$lib/components/base/PathInput.svelte";
    import { ChevronRight } from "@lucide/svelte";
    import { commands, type InputValue, type Porter, type InstallDraft } from "$lib/bindings";
    import { openInstallConfig } from "$lib/stores/operation";

    let input = $state("");
    let inputError = $state("");
    let porterSelectOpen = $state(false);
    let pendingInputValue = $state<InputValue | null>(null);
    let matchedPorters = $state<Porter[]>([]);
    let selectedPorterIdentifier = $state("");

    const canContinue = $derived(Boolean(input.trim()));

    async function handleContinue() {
        inputError = "";

        const trimmedInput = input.trim();

        if (!trimmedInput) {
            inputError = "Please enter a valid file or folder path.";
            return;
        }

        try {
            const inputValue = await commands.getInputValue(trimmedInput);
            if (!inputValue) {
                inputError = "Unable to parse the input source.";
                return;
            }

            const porters = await commands.getMatchingPorters(inputValue);
            if (!porters || porters.length === 0) {
                inputError = "No compatible porter found for this input.";
                return;
            }

            if (porters.length === 1) {
                const porter = porters[0];
                const draft: InstallDraft = {
                    porter,
                    inputValue: inputValue,
                };
                openInstallConfig(draft);
            } else {
                pendingInputValue = inputValue;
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
        if (porterSelectOpen || !pendingInputValue) return;

        if (selectedPorterIdentifier) {
            const porter = matchedPorters.find(
                (p) => p.manifest.identifier === selectedPorterIdentifier,
            );
            if (!porter) return;

            const inputValue = pendingInputValue;
            pendingInputValue = null;
            matchedPorters = [];
            selectedPorterIdentifier = "";

            const draft = {
                porter,
                inputValue,
            } satisfies InstallDraft;
            openInstallConfig(draft);
        } else {
            pendingInputValue = null;
            matchedPorters = [];
        }
    });
</script>

<div class="flex flex-col gap-6">
    <PathInput bind:value={input} bind:error={inputError} />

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
