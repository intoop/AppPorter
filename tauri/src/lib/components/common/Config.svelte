<script module lang="ts">
    import type {
        Config,
        Input as InputConfig,
        InputType,
        JsonValue,
        SelectType,
    } from "$lib/bindings";

    type SelectOption = { value: string; label: string };

    export function normalizeValues(
        valueSource: JsonValue | Record<string, JsonValue> | undefined,
        configSource: Config,
    ): Record<string, JsonValue> {
        const source =
            valueSource !== null &&
            valueSource !== undefined &&
            typeof valueSource === "object" &&
            !Array.isArray(valueSource)
                ? valueSource
                : {};
        const normalized: Record<string, JsonValue> = {};
        for (const section of configSource) {
            for (const input of section.config) {
                normalized[input.name] = normalizeValue(input, source[input.name]);
            }
        }
        return normalized;
    }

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
            if (!Array.isArray(value) || value.length === 0) {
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
        if (isSelectInput(input.type)) {
            const selectType = getSelectType(input.type);
            const options = getSelectOptions(input.type);
            if (selectType === "multiple") {
                if (!Array.isArray(input.default)) {
                    return [];
                }
                const optionValues = new Set(options.map((option) => option.value));
                return input.default.filter(
                    (value): value is string =>
                        typeof value === "string" && optionValues.has(value),
                );
            }
            if (
                typeof input.default === "string" &&
                options.some((option) => option.value === input.default)
            ) {
                return input.default;
            }
            return options[0]?.value ?? "";
        }
        if (input.default !== null && input.default !== undefined) {
            return input.default;
        }
        switch (input.type) {
            case "string":
            case "path":
                return "";
            case "number":
                return 0;
            case "bool":
                return false;
            default:
                return "";
        }
    }

    function normalizeValue(input: InputConfig, value: JsonValue | undefined): JsonValue {
        if (value === undefined) {
            return getDefaultValue(input);
        }
        if (isSelectInput(input.type)) {
            const selectType = getSelectType(input.type);
            const options = getSelectOptions(input.type);
            const optionValues = new Set(options.map((option) => option.value));
            if (selectType === "multiple") {
                if (!Array.isArray(value)) {
                    return getDefaultValue(input);
                }
                return value.filter(
                    (item): item is string => typeof item === "string" && optionValues.has(item),
                );
            }
            if (typeof value === "string" && optionValues.has(value)) {
                return value;
            }
            return getDefaultValue(input);
        }
        switch (input.type) {
            case "string":
            case "path":
                return typeof value === "string" ? value : getDefaultValue(input);
            case "number":
                return typeof value === "number" ? value : getDefaultValue(input);
            case "bool":
                return typeof value === "boolean" ? value : getDefaultValue(input);
            default:
                return value;
        }
    }
</script>

<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import * as Field from "$lib/components/ui/field/index.js";
    import { Input } from "$lib/components/ui/input";
    import * as Select from "$lib/components/ui/select";
    import { Switch } from "$lib/components/ui/switch";
    import { FolderOpen, Settings } from "@lucide/svelte";
    import { open as openDialog } from "@tauri-apps/plugin-dialog";

    type Props = {
        config: Config;
        values: Record<string, JsonValue>;
    };

    let { config, values = $bindable() }: Props = $props();

    const fieldContentClass =
        "min-w-0 @md/field-group:ml-auto @md/field-group:w-96 @md/field-group:max-w-[52%] @md/field-group:flex-none";
    const switchFieldContentClass = `${fieldContentClass} @md/field-group:items-end`;

    function getBoolValue(input: InputConfig): boolean {
        const value = values[input.name];
        if (typeof value === "boolean") {
            return value;
        }
        return input.default === true;
    }

    function updateValue(name: string, value: JsonValue) {
        values[name] = value;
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

    function isSameJsonValue(left: JsonValue | undefined, right: JsonValue): boolean {
        return JSON.stringify(left) === JSON.stringify(right);
    }

    $effect(() => {
        for (const section of config) {
            for (const input of section.config) {
                const value = values[input.name];
                const normalized = normalizeValue(input, value);
                if (!isSameJsonValue(value, normalized)) {
                    values[input.name] = normalized;
                }
            }
        }
    });
</script>

<div class="mx-auto flex w-full max-w-2xl flex-col gap-4">
    {#each config as section (section.name)}
        <Card.Root size="sm" class="rounded-lg">
            <Card.Header class="pb-0">
                <Card.Title class="flex items-center gap-2 text-base font-semibold">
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
                                    <Input bind:value={values[input.name] as string} />
                                {:else if input.type === "number"}
                                    <Input
                                        type="number"
                                        value={String(values[input.name] ?? "")}
                                        oninput={(event) => {
                                            const nextValue = Number(event.currentTarget.value);
                                            updateValue(
                                                input.name,
                                                Number.isNaN(nextValue) ? 0 : nextValue,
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
                                            bind:value={values[input.name] as string}
                                        />
                                        <Button
                                            class="shrink-0"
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
                                            bind:value={values[input.name] as string[]}
                                            type="multiple"
                                        >
                                            <Select.Trigger class="w-full min-w-0">
                                                {getSelectDisplay(
                                                    values[input.name],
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
                                            bind:value={values[input.name] as string}
                                            type="single"
                                        >
                                            <Select.Trigger class="w-full min-w-0">
                                                {getSelectDisplay(
                                                    values[input.name],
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
