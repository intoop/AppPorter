<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import * as Field from "$lib/components/ui/field/index.js";
    import * as Sheet from "$lib/components/ui/sheet/index.js";
    import { Input } from "$lib/components/ui/input";
    import { Spinner } from "$lib/components/ui/spinner";
    import { Switch } from "$lib/components/ui/switch";
    import * as Select from "$lib/components/ui/select";
    import { FolderOpen, Settings } from "@lucide/svelte";
    import { open as openDialog } from "@tauri-apps/plugin-dialog";
    import { commands } from "$lib/bindings";
    import { openOperationConfirm } from "$lib/stores/operation";
    import type {
        Config,
        JsonValue,
        SelectType,
        Section,
        InputType,
        Input as InputConfig,
        InstallDraft,
    } from "$lib/bindings";

    type SelectOption = { value: string; label: string };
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
    const fieldContentClass =
        "min-w-0 @md/field-group:ml-auto @md/field-group:w-96 @md/field-group:max-w-[52%] @md/field-group:flex-none";
    const switchFieldContentClass = `${fieldContentClass} @md/field-group:items-end`;

    const sections = $derived(() => {
        if (!config) {
            return [] as Section[];
        }
        return config;
    });

    function getSelectType(inputType: InputType): SelectType {
        if (inputType === "scope") {
            return "single";
        }
        if (inputType === "executableType") {
            return "single";
        }
        if (typeof inputType === "object" && inputType !== null && "select" in inputType) {
            return inputType.select[0];
        }
        return "single";
    }

    function getSelectOptions(inputType: InputType): SelectOption[] {
        if (inputType === "scope") {
            return [
                { value: "currentUser", label: "Current User" },
                { value: "allUsers", label: "All Users" },
            ];
        }
        if (inputType === "executableType") {
            return [
                { value: "gui", label: "GUI" },
                { value: "cli", label: "CLI" },
            ];
        }
        if (typeof inputType === "object" && inputType !== null && "select" in inputType) {
            return inputType.select[1].map((option) => ({
                value: option,
                label: option,
            }));
        }
        return [];
    }

    function getSelectDisplay(
        value: JsonValue,
        options: SelectOption[],
        selectType: SelectType,
    ): string {
        if (selectType === "multiple") {
            if (!Array.isArray(value)) {
                return "Select options";
            }
            if (value.length === 0) {
                return "Select options";
            }
            const labels = value
                .map((item) => options.find((option) => option.value === item)?.label)
                .filter((label): label is string => Boolean(label));
            return labels.length > 0 ? labels.join(", ") : "Select options";
        }
        if (typeof value === "string") {
            return options.find((option) => option.value === value)?.label ?? "Select option";
        }
        return "Select option";
    }

    function isSelectInput(type: InputType): boolean {
        return (
            type === "scope" ||
            type === "executableType" ||
            (typeof type === "object" && type !== null && "select" in type)
        );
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

    function updateValue(name: string, value: JsonValue) {
        configResult[name] = value;
    }

    function getDraftToken(draft: InstallDraft): number {
        const token = draftTokens.get(draft);
        if (token !== undefined) {
            return token;
        }
        nextDraftToken += 1;
        draftTokens.set(draft, nextDraftToken);
        return nextDraftToken;
    }

    function normalizeConfigValues(values: JsonValue): Record<string, JsonValue> {
        const normalized: Record<string, JsonValue> = {};
        if (values === null || typeof values !== "object" || Array.isArray(values)) {
            return normalized;
        }
        for (const [key, value] of Object.entries(values)) {
            if (value !== undefined) {
                normalized[key] = value;
            }
        }
        return normalized;
    }

    function getBoolValue(input: InputConfig): boolean {
        const value = configResult[input.name];
        if (typeof value === "boolean") {
            return value;
        }
        return input.default === true;
    }

    async function selectPath(name: string) {
        const selected = await openDialog({
            multiple: false,
            directory: false,
        });
        if (selected) {
            updateValue(name, selected);
        }
    }

    async function loadConfig() {
        loading = true;
        loadError = null;
        try {
            if (!draft.entryInput) {
                loadError = "Missing installation source";
                return;
            }

            const result = await commands.draftConfig({ install: draft });
            config = result.config;
            configState = result.state;
            configResult = draft.configResult
                ? normalizeConfigValues(draft.configResult.config)
                : {};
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
        try {
            draft.configResult = { state: configState, config: configResult };
            const operation = await commands.planOperation({ install: draft });
            if (!("install" in operation)) {
                return;
            }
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

    $effect(() => {
        for (const section of sections()) {
            for (const input of section.config) {
                if (configResult[input.name] === undefined) {
                    configResult[input.name] = getDefaultValue(input);
                }
            }
        }
    });
</script>

<Sheet.Root bind:open>
    <Sheet.Content
        side="bottom"
        class="flex h-[95vh] max-h-[95vh] min-h-0 gap-0 overflow-hidden rounded-t-lg p-0"
    >
        <div class="flex min-h-0 flex-1 flex-col overflow-hidden">
            <Sheet.Header class="shrink-0 border-b px-6 py-4">
                <Sheet.Title class="flex items-center gap-2">
                    <Settings class="size-4" />
                    Configure Installation
                </Sheet.Title>
                <Sheet.Description>Review installation options before continuing</Sheet.Description>
            </Sheet.Header>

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
                {:else}
                    <div class="mx-auto flex w-full max-w-5xl flex-col gap-4">
                        {#each sections() as section (section.name)}
                            <Card.Root size="sm" class="rounded-lg">
                                <Card.Header class="pb-0">
                                    <Card.Title
                                        class="flex items-center gap-2 text-base font-semibold"
                                    >
                                        <Settings class="size-4" />
                                        {section.name}
                                    </Card.Title>
                                </Card.Header>
                                <Card.Content>
                                    <Field.Group class="gap-5">
                                        {#each section.config as input (input.name)}
                                            <Field.Field
                                                orientation="responsive"
                                                class="@md/field-group:has-[>[data-slot=field-content]]:items-center"
                                            >
                                                <Field.Label>{input.label}</Field.Label>
                                                <Field.Content
                                                    class={input.type === "bool"
                                                        ? switchFieldContentClass
                                                        : fieldContentClass}
                                                >
                                                    {#if input.type === "string"}
                                                        <Input
                                                            bind:value={
                                                                configResult[input.name] as string
                                                            }
                                                        />
                                                    {:else if input.type === "number"}
                                                        <Input
                                                            type="number"
                                                            value={String(
                                                                configResult[input.name] ?? "",
                                                            )}
                                                            oninput={(event) => {
                                                                const nextValue = Number(
                                                                    (
                                                                        event.currentTarget as HTMLInputElement
                                                                    ).value,
                                                                );
                                                                updateValue(
                                                                    input.name,
                                                                    Number.isNaN(nextValue)
                                                                        ? 0
                                                                        : nextValue,
                                                                );
                                                            }}
                                                        />
                                                    {:else if input.type === "bool"}
                                                        <Switch
                                                            checked={getBoolValue(input)}
                                                            onCheckedChange={(checked) =>
                                                                updateValue(input.name, checked)}
                                                        />
                                                    {:else if input.type === "path"}
                                                        <div class="flex gap-2">
                                                            <Input
                                                                class="flex-1"
                                                                bind:value={
                                                                    configResult[
                                                                        input.name
                                                                    ] as string
                                                                }
                                                            />
                                                            <Button
                                                                class="shrink-0"
                                                                variant="outline"
                                                                size="icon"
                                                                onclick={() =>
                                                                    selectPath(input.name)}
                                                            >
                                                                <FolderOpen class="size-4" />
                                                            </Button>
                                                        </div>
                                                    {:else if isSelectInput(input.type)}
                                                        {@const selectType = getSelectType(
                                                            input.type,
                                                        )}
                                                        {@const options = getSelectOptions(
                                                            input.type,
                                                        )}
                                                        {#if selectType === "multiple"}
                                                            <Select.Root
                                                                bind:value={
                                                                    configResult[
                                                                        input.name
                                                                    ] as string[]
                                                                }
                                                                type="multiple"
                                                            >
                                                                <Select.Trigger
                                                                    class="w-full min-w-0"
                                                                >
                                                                    {getSelectDisplay(
                                                                        configResult[input.name],
                                                                        options,
                                                                        selectType,
                                                                    )}
                                                                </Select.Trigger>
                                                                <Select.Content>
                                                                    {#each options as option (option.value)}
                                                                        <Select.Item
                                                                            value={option.value}
                                                                            label={option.label}
                                                                        >
                                                                            {option.label}
                                                                        </Select.Item>
                                                                    {/each}
                                                                </Select.Content>
                                                            </Select.Root>
                                                        {:else}
                                                            <Select.Root
                                                                bind:value={
                                                                    configResult[
                                                                        input.name
                                                                    ] as string
                                                                }
                                                                type="single"
                                                            >
                                                                <Select.Trigger
                                                                    class="w-full min-w-0"
                                                                >
                                                                    {getSelectDisplay(
                                                                        configResult[input.name],
                                                                        options,
                                                                        selectType,
                                                                    )}
                                                                </Select.Trigger>
                                                                <Select.Content>
                                                                    {#each options as option (option.value)}
                                                                        <Select.Item
                                                                            value={option.value}
                                                                            label={option.label}
                                                                        >
                                                                            {option.label}
                                                                        </Select.Item>
                                                                    {/each}
                                                                </Select.Content>
                                                            </Select.Root>
                                                        {/if}
                                                    {/if}
                                                </Field.Content>
                                            </Field.Field>
                                        {/each}
                                    </Field.Group>
                                </Card.Content>
                            </Card.Root>
                        {/each}
                    </div>
                {/if}
            </div>

            <Sheet.Footer class="shrink-0 border-t px-6 py-4">
                <Button onclick={install} disabled={loading || installing || !ready}>Install</Button
                >
            </Sheet.Footer>
        </div>
    </Sheet.Content>
</Sheet.Root>
