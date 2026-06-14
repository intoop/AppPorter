<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import * as Dialog from "$lib/components/ui/dialog";
    import { Spinner } from "$lib/components/ui/spinner";
    import ConfigForm, { normalizeValues } from "$lib/components/common/Config.svelte";
    import { Settings } from "@lucide/svelte";
    import { commands } from "$lib/bindings";
    import { openOperationConfirm } from "$lib/stores/operation";
    import { tick } from "svelte";
    import type { Config, JsonValue, InstallDraft } from "$lib/bindings";

    type Props = {
        open?: boolean;
        draft: InstallDraft;
    };

    let { open = $bindable(true), draft }: Props = $props();

    let ready = $state(false);
    let loading = $state(false);
    let installing = $state(false);
    let loadedDraftToken = $state<number | null>(null);

    let configResult = $state<Record<string, JsonValue>>({});
    let configState = $state<JsonValue>(null);

    let config: Config | null = $state(null);
    let loadError = $state<string | null>(null);
    const draftTokens = new WeakMap<InstallDraft, number>();
    let nextDraftToken = 0;

    function getDraftToken(draft: InstallDraft): number {
        const token = draftTokens.get(draft);
        if (token !== undefined) {
            return token;
        }
        nextDraftToken += 1;
        draftTokens.set(draft, nextDraftToken);
        return nextDraftToken;
    }

    async function loadConfig() {
        loading = true;
        loadError = null;
        try {
            if (!draft.inputValue) {
                loadError = "Missing installation source";
                return;
            }

            const result = await commands.draftConfig({ install: draft });
            config = result.config;
            configState = result.state;
            configResult = draft.configResult
                ? normalizeValues(draft.configResult.config, result.config)
                : normalizeValues(null, result.config);
            ready = true;
        } catch (error) {
            console.error(error);
            loadError = "Failed to load configuration";
            config = null;
            configResult = {};
            configState = null;
            ready = false;
        } finally {
            loading = false;
        }
    }

    async function install() {
        if (installing || loading || !ready) {
            return;
        }
        installing = true;
        loadError = null;
        try {
            configResult = normalizeValues(configResult, config ?? []);
            draft.configResult = { state: configState, config: configResult };
            const operation = await commands.planOperation({ install: draft });
            if (!("install" in operation)) {
                return;
            }
            open = false;
            await tick();
            openOperationConfirm(operation);
        } catch (error) {
            console.error(error);
            loadError = "Failed to prepare installation";
        } finally {
            installing = false;
        }
    }

    $effect(() => {
        const draftToken = getDraftToken(draft);
        if (!open || draftToken === loadedDraftToken) {
            return;
        }
        loadedDraftToken = draftToken;
        ready = false;
        void loadConfig();
    });

    $effect(() => {
        if (!ready) {
            return;
        }
        draft.configResult = { state: configState, config: configResult };
    });
</script>

<Dialog.Root bind:open>
    <Dialog.Content
        class="flex h-[95vh] max-h-[calc(100vh-2rem)] min-h-0 max-w-2xl gap-0 overflow-hidden p-0 sm:max-w-2xl"
    >
        <div class="flex min-h-0 flex-1 flex-col overflow-hidden">
            <Dialog.Header class="shrink-0 border-b px-6 py-4 pr-12">
                <Dialog.Title class="flex items-center gap-2">
                    <Settings class="size-4" />
                    Configure Installation
                </Dialog.Title>
                <Dialog.Description
                    >Review installation options before continuing</Dialog.Description
                >
            </Dialog.Header>

            <div class="min-h-0 flex-1 overflow-y-auto px-6 py-5">
                {#if loading}
                    <div class="flex h-full items-center justify-center">
                        <div class="flex items-center gap-2">
                            <Spinner />
                            <span class="text-muted-foreground text-sm"
                                >Loading configuration...</span
                            >
                        </div>
                    </div>
                {:else if loadError}
                    <div class="flex h-full items-center justify-center">
                        <p class="text-destructive text-sm">{loadError}</p>
                    </div>
                {:else if config}
                    <ConfigForm {config} bind:values={configResult} />
                {/if}
            </div>

            <Dialog.Footer class="shrink-0 border-t px-6 py-4">
                <Button onclick={install} disabled={loading || installing || !ready}>
                    {installing ? "Preparing..." : "Install"}
                </Button>
            </Dialog.Footer>
        </div>
    </Dialog.Content>
</Dialog.Root>
