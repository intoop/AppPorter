<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import { ArrowLeft } from "@lucide/svelte";
    import { onMount } from "svelte";
    import type { JsonValue } from "$lib/bindings";
    import { installState, type PorterInstallState } from "$lib/stores/install";
    import Install from "$lib/components/operation/Install.svelte";
    import ConfigView from "$lib/components/operation/Config.svelte";

    let porterState: PorterInstallState | null = $state(null);
    let selectResults: Record<string, JsonValue> = $state({});
    let configValues: Record<string, JsonValue> = $state({});
    let ready = $state(false);
    let loading = $state(true);
    let showInstallProgress = $state(false);

    onMount(() => {
        const stored = $installState;
        if (!stored) {
            goto("/install/home");
            return;
        }
        porterState = stored;
    });

    function handleBack() {
        if (!porterState) {
            goto("/install/home");
            return;
        }

        const requiresFileViewer =
            (porterState.entryInput.type === "archive" || porterState.entryInput.type === "dir") &&
            (typeof selectResults.child_path !== "string" ||
                selectResults.child_path.trim().length === 0);

        if (requiresFileViewer) {
            goto("/install/preview");
        } else {
            goto("/install/home");
        }
    }

    function handleInstallClick() {
        if (!porterState) {
            return;
        }
        installState.set({ ...porterState, selectResults, configValues });
        showInstallProgress = true;
    }
</script>

<div class="flex h-full flex-col">
    <div class="flex flex-1 flex-col gap-6 overflow-y-auto p-4">
        {#if porterState}
            <ConfigView
                {porterState}
                bind:selectResults
                bind:configValues
                bind:ready
                bind:loading
            />
        {/if}
    </div>

    <div class="flex items-center justify-between border-t p-4">
        <Button onclick={handleBack} variant="outline" class="flex items-center gap-2">
            <ArrowLeft class="size-4" />
            Back
        </Button>
        <Button
            onclick={handleInstallClick}
            disabled={!ready || loading}
            class="flex items-center gap-2"
        >
            Install
        </Button>
    </div>
</div>

{#if porterState}
    <Install
        bind:open={showInstallProgress}
        entryInput={porterState.entryInput}
        {configValues}
        metadata={porterState.metadata}
    />
{/if}
