<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { ArrowLeft } from "@lucide/svelte";
    import { onMount } from "svelte";
    import { commands } from "$lib/bindings";
    import type {
        EntryInput,
        JsonValue,
        Section,
        Config,
        Input as InputConfig,
        InputType,
        SelectType,
    } from "$lib/bindings";
    import { installState, type PorterInstallState } from "$lib/stores/install";
    import Install from "$lib/components/operation/Install.svelte";
    import ConfigView from "$lib/components/operation/Config.svelte";

    let porterState: PorterInstallState | null = $state(null);
    let config: Config | null = $state(null);
    let selectResults: Record<string, JsonValue> = $state({});
    let configValues: Record<string, JsonValue> = $state({});
    let loading = $state(true);
    let loadError = $state<string | null>(null);
    let ready = $state(false);
    let showInstallProgress = $state(false);

    const sections = $derived(() => {
        if (!config || !porterState) {
            return [] as Section[];
        }
        const entrySections =
            porterState.entryInput.type === "archive"
                ? config.archive
                : porterState.entryInput.type === "dir"
                  ? config.dir
                  : config.executable;
        return [...config.all, ...entrySections];
    });

    onMount(async () => {
        const stored = $installState;
        if (!stored) {
            goto("/install/home");
            return;
        }
        porterState = stored;
        await loadConfig(stored);
    });

    $effect(() => {
        if (!ready || !porterState) {
            return;
        }
        installState.set({ ...porterState, selectResults, configValues });
    });

    async function loadConfig(state: PorterInstallState) {
        loading = true;
        loadError = null;
        try {
            const selected =
                state.selectResults ??
                (await commands.getPorterSelect(
                    state.porterIdentifier,
                    state.entryInput,
                ));
            selectResults = selected;

            const requiresFileViewer =
                (state.entryInput.type === "archive" ||
                    state.entryInput.type === "dir") &&
                (typeof selected.child_path !== "string" ||
                    selected.child_path.trim().length === 0);

            if (requiresFileViewer) {
                installState.set({ ...state, selectResults: selected });
                goto("/install/preview");
                return;
            }

            const result = await commands.getPorterConfig(
                state.porterIdentifier,
                state.entryInput,
                selected,
            );
            config = result;

            const availableSections = getSections(
                result,
                state.entryInput.type,
            );
            const defaults = buildDefaultValues(availableSections);
            configValues = state.configValues
                ? { ...defaults, ...state.configValues }
                : defaults;
            ready = true;
        } catch (error) {
            console.error(error);
            loadError = "Failed to load configuration";
            config = null;
            selectResults = {};
            configValues = {};
            ready = false;
        } finally {
            loading = false;
        }
    }

    function getSections(
        result: Config,
        entryType: EntryInput["type"],
    ): Section[] {
        const entrySections =
            entryType === "archive"
                ? result.archive
                : entryType === "dir"
                  ? result.dir
                  : result.executable;
        return [...result.all, ...entrySections];
    }

    function isSelectInput(type: InputType): boolean {
        return (
            type === "scope" ||
            type === "executable_type" ||
            (typeof type === "object" && type !== null && "select" in type)
        );
    }

    function getSelectType(inputType: InputType): SelectType {
        if (inputType === "scope") {
            return "single";
        }
        if (inputType === "executable_type") {
            return "single";
        }
        if (
            typeof inputType === "object" &&
            inputType !== null &&
            "select" in inputType
        ) {
            return inputType.select[0];
        }
        return "single";
    }

    function getSelectOptions(
        inputType: InputType,
    ): { value: string; label: string }[] {
        if (inputType === "scope") {
            return [
                { value: "current_user", label: "Current User" },
                { value: "all_users", label: "All Users" },
            ];
        }
        if (inputType === "executable_type") {
            return [
                { value: "gui", label: "GUI" },
                { value: "cli", label: "CLI" },
            ];
        }
        if (
            typeof inputType === "object" &&
            inputType !== null &&
            "select" in inputType
        ) {
            return inputType.select[1].map((option) => ({
                value: option,
                label: option,
            }));
        }
        return [];
    }

    function getDefaultValue(input: InputConfig): JsonValue {
        if (input.default !== null && input.default !== undefined) {
            return input.default;
        }
        if (isSelectInput(input.type)) {
            const selectType = getSelectType(input.type);
            const options = getSelectOptions(input.type);
            if (selectType === "multiple") {
                return [];
            }
            return options[0]?.value ?? "";
        }
        switch (input.type) {
            case "string":
                return "";
            case "number":
                return 0;
            case "bool":
                return false;
            case "path":
                return "";
            default:
                return "";
        }
    }

    function buildDefaultValues(availableSections: Section[]) {
        const values: Record<string, JsonValue> = {};
        for (const section of availableSections) {
            for (const input of section.config) {
                values[input.name] = getDefaultValue(input);
            }
        }
        return values;
    }

    function handleBack() {
        if (!porterState) {
            goto("/install/home");
            return;
        }

        const requiresFileViewer =
            (porterState.entryInput.type === "archive" ||
                porterState.entryInput.type === "dir") &&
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
        {#if loading}
            <Card.Root>
                <Card.Content class="flex items-center justify-center p-8">
                    <div class="flex items-center gap-2">
                        <div
                            class="border-primary size-4 animate-spin rounded-full border-2 border-t-transparent"
                        ></div>
                        <span class="text-sm">Loading configuration...</span>
                    </div>
                </Card.Content>
            </Card.Root>
        {:else if loadError}
            <Card.Root>
                <Card.Content class="p-6">
                    <p class="text-destructive text-sm">{loadError}</p>
                </Card.Content>
            </Card.Root>
        {:else}
            <ConfigView sections={sections()} bind:configValues />
        {/if}
    </div>

    <div class="flex items-center justify-between border-t p-4">
        <Button
            onclick={handleBack}
            variant="outline"
            class="flex items-center gap-2"
        >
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
        porterIdentifier={porterState.porterIdentifier}
        entryInput={porterState.entryInput}
        {selectResults}
        {configValues}
        metadata={porterState.metadata}
    />
{/if}
