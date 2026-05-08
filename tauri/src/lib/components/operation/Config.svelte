<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import { Label } from "$lib/components/ui/label";
    import { Switch } from "$lib/components/ui/switch";
    import * as Select from "$lib/components/ui/select";
    import { FolderOpen, Settings } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import type {
        JsonValue,
        SelectType,
        Section,
        InputType,
        Input as InputConfig,
    } from "$lib/bindings";

    type SelectOption = { value: string; label: string };

    let {
        sections,
        configValues = $bindable({}),
    }: {
        sections: Section[];
        configValues: Record<string, JsonValue>;
    } = $props();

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
        const selected = await open({
            multiple: false,
            directory: false,
        });
        if (selected) {
            updateValue(name, selected);
        }
    }

    $effect(() => {
        for (const section of sections) {
            for (const input of section.config) {
                if (configValues[input.name] === undefined) {
                    configValues[input.name] = getDefaultValue(input);
                }
            }
        }
    });
</script>

<div class="flex flex-col gap-6">
    {#each sections as section (section.name)}
        <Card.Root>
            <Card.Header>
                <Card.Title class="flex items-center gap-2 text-lg font-semibold">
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
                                    bind:value={configValues[input.name] as string}
                                />
                            {:else if input.type === "number"}
                                <Input
                                    type="number"
                                    class="flex-1"
                                    value={String(configValues[input.name] ?? "")}
                                    oninput={(event) => {
                                        const nextValue = Number(
                                            (event.currentTarget as HTMLInputElement).value,
                                        );
                                        updateValue(
                                            input.name,
                                            Number.isNaN(nextValue) ? 0 : nextValue,
                                        );
                                    }}
                                />
                            {:else if input.type === "bool"}
                                <Switch
                                    checked={getBoolValue(input)}
                                    onCheckedChange={(checked) => updateValue(input.name, checked)}
                                />
                            {:else if input.type === "path"}
                                <div class="flex flex-1 gap-2">
                                    <Input
                                        class="flex-1"
                                        bind:value={configValues[input.name] as string}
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
                                        bind:value={configValues[input.name] as string[]}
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
                                        bind:value={configValues[input.name] as string}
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
