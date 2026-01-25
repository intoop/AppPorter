<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import { Label } from "$lib/components/ui/label";
    import { Switch } from "$lib/components/ui/switch";
    import * as Select from "$lib/components/ui/select";
    import { ArrowLeft, FolderOpen, Settings } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import { onMount } from "svelte";
    import { commands } from "$lib/bindings";
    import type {
        Entries,
        EntryInput,
        JsonValue,
        SelectInput,
        SelectType,
        Section,
        Config,
        InputType,
        Metadata,
        Input as InputConfig,
    } from "$lib/bindings";

    type PorterInstallState = {
        porterIdentifier: string;
        entryInput: EntryInput;
        metadata: Metadata;
        entries: Entries;
        configValues?: Record<string, JsonValue>;
    };

    type SelectOption = { value: string; label: string };

    const STORAGE_KEY = "appporter.install.porter";

    let porterState: PorterInstallState | null = $state(null);
    let config: Config | null = $state(null);
    let configValues: Record<string, JsonValue> = $state({});
    let loading = $state(true);
    let loadError = $state<string | null>(null);
    let ready = $state(false);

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
        const stored = readState();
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
        persistState({ ...porterState, configValues });
    });

    function readState(): PorterInstallState | null {
        const raw = sessionStorage.getItem(STORAGE_KEY);
        if (!raw) {
            return null;
        }
        try {
            return JSON.parse(raw) as PorterInstallState;
        } catch {
            return null;
        }
    }

    function persistState(nextState: PorterInstallState) {
        sessionStorage.setItem(STORAGE_KEY, JSON.stringify(nextState));
    }

    async function loadConfig(state: PorterInstallState) {
        loading = true;
        loadError = null;
        try {
            const result = await commands.getPorterConfig(
                state.porterIdentifier,
                state.entryInput,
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

    function isSelectInput(type: InputType): type is { select: SelectInput } {
        return typeof type === "object" && type !== null && "select" in type;
    }

    function getSelectType(selectInput: SelectInput): SelectType {
        if (selectInput === "scope") {
            return "single";
        }
        return selectInput.custom[0];
    }

    function getSelectOptions(selectInput: SelectInput): SelectOption[] {
        if (selectInput === "scope") {
            return [
                { value: "current_user", label: "Current User" },
                { value: "all_users", label: "All Users" },
            ];
        }
        return selectInput.custom[1].map((option) => ({
            value: option,
            label: option,
        }));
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
                .map(
                    (item) =>
                        options.find((option) => option.value === item)?.label,
                )
                .filter((label): label is string => Boolean(label));
            return labels.length > 0 ? labels.join(", ") : "Select options";
        }
        if (typeof value === "string") {
            return (
                options.find((option) => option.value === value)?.label ??
                "Select option"
            );
        }
        return "Select option";
    }

    function getDefaultValue(input: InputConfig): JsonValue {
        if (input.default !== null && input.default !== undefined) {
            return input.default;
        }
        if (isSelectInput(input.type)) {
            const selectInput = input.type.select;
            const selectType = getSelectType(selectInput);
            const options = getSelectOptions(selectInput);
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

    function updateValue(name: string, value: JsonValue) {
        configValues = { ...configValues, [name]: value };
    }

    async function selectPath(name: string) {
        const selected = await open({
            multiple: false,
            directory: false,
        });
        if (selected) {
            updateValue(name, selected);
        }
    }

    function handleBack() {
        if (!porterState) {
            goto("/install/home");
            return;
        }
        if (
            porterState.entryInput.type === "archive" &&
            porterState.entries.archive.enable_select
        ) {
            goto("/install/preview");
        } else {
            goto("/install/home");
        }
    }

    function handleInstallClick() {
        if (!porterState) {
            return;
        }
        persistState({ ...porterState, configValues });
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
            {#each sections() as section (section.name)}
                <Card.Root>
                    <Card.Header>
                        <Card.Title
                            class="flex items-center gap-2 text-lg font-semibold"
                        >
                            <Settings class="mr-2 size-4" />
                            {section.name}
                        </Card.Title>
                    </Card.Header>
                    <Card.Content>
                        <div class="flex flex-col gap-4">
                            {#each section.config as input (input.name)}
                                <div class="flex items-center gap-4">
                                    <Label class="w-40">{input.label}</Label>
                                    {#if input.type === "string"}
                                        <Input
                                            class="flex-1"
                                            bind:value={
                                                configValues[
                                                    input.name
                                                ] as string
                                            }
                                        />
                                    {:else if input.type === "number"}
                                        <Input
                                            type="number"
                                            class="flex-1"
                                            value={String(
                                                configValues[input.name] ?? "",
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
                                            bind:checked={
                                                configValues[
                                                    input.name
                                                ] as boolean
                                            }
                                        />
                                    {:else if input.type === "path"}
                                        <div class="flex flex-1 gap-2">
                                            <Input
                                                class="flex-1"
                                                bind:value={
                                                    configValues[
                                                        input.name
                                                    ] as string
                                                }
                                            />
                                            <Button
                                                variant="outline"
                                                size="icon"
                                                onclick={() =>
                                                    selectPath(input.name)}
                                            >
                                                <FolderOpen class="size-4" />
                                            </Button>
                                        </div>
                                    {:else if isSelectInput(input.type)}
                                        {@const selectInput = input.type.select}
                                        {@const selectType =
                                            getSelectType(selectInput)}
                                        {@const options =
                                            getSelectOptions(selectInput)}
                                        {#if selectType === "multiple"}
                                            <Select.Root
                                                bind:value={
                                                    configValues[
                                                        input.name
                                                    ] as string[]
                                                }
                                                type="multiple"
                                            >
                                                <Select.Trigger class="w-full">
                                                    {getSelectDisplay(
                                                        configValues[
                                                            input.name
                                                        ],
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
                                                    configValues[
                                                        input.name
                                                    ] as string
                                                }
                                                type="single"
                                            >
                                                <Select.Trigger class="w-full">
                                                    {getSelectDisplay(
                                                        configValues[
                                                            input.name
                                                        ],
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
                                </div>
                            {/each}
                        </div>
                    </Card.Content>
                </Card.Root>
            {/each}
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
