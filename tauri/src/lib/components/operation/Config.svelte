<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import * as Drawer from "$lib/components/ui/drawer/index.js";
    import { Input } from "$lib/components/ui/input";
    import { Label } from "$lib/components/ui/label";
    import { Switch } from "$lib/components/ui/switch";
    import * as Select from "$lib/components/ui/select";
    import { FolderOpen, Settings } from "@lucide/svelte";
    import { open as openDialog } from "@tauri-apps/plugin-dialog";
    import { commands } from "$lib/bindings";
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

    let selectResults = $state<Record<string, JsonValue>>({});
    let configValues = $state<Record<string, JsonValue>>({});

    let config: Config | null = $state(null);
    let loadError = $state<string | null>(null);

    const sections = $derived(() => {
        if (!config) {
            return [] as Section[];
        }
        const entrySections =
            draft.entryInput.type === "archive"
                ? config.archive
                : draft.entryInput.type === "dir"
                  ? config.dir
                  : config.executable;
        return [...config.all, ...entrySections];
    });

    function normalizeSelectResults(
        values: Partial<Record<string, JsonValue>>,
    ): Record<string, JsonValue> {
        const normalized: Record<string, JsonValue> = {};
        for (const [key, value] of Object.entries(values)) {
            if (value !== undefined) {
                normalized[key] = value;
            }
        }
        return normalized;
    }

    function getSelectType(inputType: InputType): SelectType {
        if (inputType === "scope") {
            return "single";
        }
        if (inputType === "executable_type") {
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
            type === "executable_type" ||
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
        configValues[name] = value;
    }

    function getBoolValue(input: InputConfig): boolean {
        const value = configValues[input.name];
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
            const selectedRaw =
                porterState.selectResults ?? (await commands.porterSelect(porterState.entryInput));
            const selected = normalizeSelectResults(selectedRaw);
            selectResults = selected;

            const requiresFileViewer =
                (porterState.entryInput.type === "archive" ||
                    porterState.entryInput.type === "dir") &&
                (typeof selected.child_path !== "string" ||
                    selected.child_path.trim().length === 0);

            if (requiresFileViewer) {
                installState.set({ ...porterState, selectResults: selected });
                goto("/install/preview");
                return;
            }

            config = await commands.getPorterConfig();
            configValues = porterState.configValues ? { ...porterState.configValues } : {};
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

    $effect(() => {
        ready = false;
        loadConfig();
    });

    $effect(() => {
        if (!ready) {
            return;
        }
        installState.set({ ...porterState, selectResults, configValues });
    });

    $effect(() => {
        for (const section of sections()) {
            for (const input of section.config) {
                if (configValues[input.name] === undefined) {
                    configValues[input.name] = getDefaultValue(input);
                }
            }
        }
    });
</script>

<Drawer.Root bind:open>
    <Drawer.Content class="h-full">
        <div class="flex h-[95%] flex-col">
            <Drawer.Header>
                <Drawer.Title class="flex items-center gap-2">
                    <Settings class="size-4" />
                    Configure Installation
                </Drawer.Title>
                <Drawer.Description
                    >Review installation options before continuing</Drawer.Description
                >
            </Drawer.Header>

            <div class="flex-1 overflow-y-auto px-4">
                {#if loading}
                    <div class="flex h-full items-center justify-center">
                        <div class="flex items-center gap-2">
                            <div
                                class="border-primary size-4 animate-spin rounded-full border-2 border-t-transparent"
                            ></div>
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
                    <div class="flex flex-col gap-4 pb-4">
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
                                                            configValues[input.name] as string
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
                                                        checked={getBoolValue(input)}
                                                        onCheckedChange={(checked) =>
                                                            updateValue(input.name, checked)}
                                                    />
                                                {:else if input.type === "path"}
                                                    <div class="flex flex-1 gap-2">
                                                        <Input
                                                            class="flex-1"
                                                            bind:value={
                                                                configValues[input.name] as string
                                                            }
                                                        />
                                                        <Button
                                                            variant="outline"
                                                            size="icon"
                                                            onclick={() => selectPath(input.name)}
                                                        >
                                                            <FolderOpen class="size-4" />
                                                        </Button>
                                                    </div>
                                                {:else if isSelectInput(input.type)}
                                                    {@const selectType = getSelectType(input.type)}
                                                    {@const options = getSelectOptions(input.type)}
                                                    {#if selectType === "multiple"}
                                                        <Select.Root
                                                            bind:value={
                                                                configValues[input.name] as string[]
                                                            }
                                                            type="multiple"
                                                        >
                                                            <Select.Trigger class="w-full">
                                                                {getSelectDisplay(
                                                                    configValues[input.name],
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
                                                                configValues[input.name] as string
                                                            }
                                                            type="single"
                                                        >
                                                            <Select.Trigger class="w-full">
                                                                {getSelectDisplay(
                                                                    configValues[input.name],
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
                    </div>
                {/if}
            </div>

            <Drawer.Footer>
                <Button onclick={() => (open = false)} disabled={loading}>Done</Button>
            </Drawer.Footer>
        </div>
    </Drawer.Content>
</Drawer.Root>
