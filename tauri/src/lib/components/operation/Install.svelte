<script lang="ts">
    import OperationProgress from "./Progress.svelte";
    import { Button } from "$lib/components/ui/button";
    import { Archive, CheckCircle, Copy, Folder, Play } from "@lucide/svelte";
    import {
        commands,
        type EntryInput,
        type Metadata,
        type InstallOperation,
        type Operation,
        type Porter,
        type PlanConfigResult,
        type JsonValue,
        type Task,
    } from "$lib/bindings";

    interface Props {
        porter: Porter;
        entryInput: EntryInput;
        configResult: PlanConfigResult;
        metadata?: Metadata;
        open: boolean;
    }

    let { porter, entryInput, configResult, metadata, open = $bindable(false) }: Props = $props();

    let operationTasks = $state<Task[]>([]);
    let plannedOperation = $state<InstallOperation | null>(null);
    let operation = $state<Operation | null>(null);
    let copiedIds = $state<Record<string, boolean>>({});

    const hasExe = $derived(entryInput.type === "archive" || entryInput.type === "dir");
    const installPath = $derived(getConfigString("installPath"));

    $effect(() => {
        if (open && !plannedOperation) {
            planInstall();
        }
    });

    async function planInstall() {
        try {
            const result = await commands.planPorterOperation({
                install: {
                    porter,
                    entryInput,
                    configResult,
                },
            });

            if ("install" in result) {
                plannedOperation = result.install;
                operationTasks = result.install.tasks;
                operation = result;
            }
        } catch (error) {
            console.error("Failed to plan install:", error);
        }
    }

    async function handleCopy(text: string, id: string) {
        await navigator.clipboard.writeText(text);
        copiedIds[id] = true;
        setTimeout(() => {
            copiedIds[id] = false;
        }, 2000);
    }

    function handleOpenInstallFolder() {
        // Implementation for opening folder
    }

    function handleOpenExecutable() {
        // Implementation for opening executable
    }

    function handleClose() {
        open = false;
    }

    function getConfigValue(name: string): JsonValue | null {
        const config = configResult.config;
        if (config === null || typeof config !== "object" || Array.isArray(config)) {
            return null;
        }
        return config[name] ?? null;
    }

    function getConfigString(name: string): string {
        const value = getConfigValue(name);
        return typeof value === "string" ? value : "";
    }
</script>

{#snippet icon()}
    {#if hasExe}
        <Play class="size-5" />
    {:else}
        <Archive class="size-5" />
    {/if}
{/snippet}

<OperationProgress
    bind:open
    {metadata}
    {operation}
    tasks={operationTasks}
    title={hasExe ? "Installing App" : "Extracting Tool"}
    description={hasExe
        ? "Installing application with configurations"
        : "Extracting files and configuring environment"}
    {icon}
    onClose={handleClose}
    onFinish={handleClose}
>
    {#if plannedOperation}
        <div class="space-y-4">
            <div class="space-y-2">
                <div class="flex items-center justify-between">
                    <div class="flex items-center gap-2">
                        <Folder class="size-4" />
                        <span class="text-sm font-medium">Install Path</span>
                    </div>
                    <div class="flex items-center gap-1">
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={() => handleCopy(installPath, "install")}
                        >
                            {#if copiedIds["install"]}
                                <CheckCircle class="mr-1 size-3 text-green-600" />
                                Copied
                            {:else}
                                <Copy class="mr-1 size-3" />
                                Copy
                            {/if}
                        </Button>
                        <Button variant="outline" size="sm" onclick={handleOpenInstallFolder}>
                            <Folder class="mr-1 size-3" />
                            Open Folder
                        </Button>
                    </div>
                </div>
                <p class="bg-muted rounded p-2 text-sm font-medium break-all select-text">
                    {installPath}
                </p>
            </div>

            <div class="space-y-2">
                <div class="flex items-center justify-between">
                    <div class="flex items-center gap-2">
                        <Play class="size-4" />
                        <span class="text-sm font-medium">{plannedOperation.newApp.name} ID</span>
                    </div>
                    <div class="flex items-center gap-1">
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={() => handleCopy(plannedOperation!.newApp.id, "app-id")}
                        >
                            {#if copiedIds["app-id"]}
                                <CheckCircle class="mr-1 size-3 text-green-600" />
                                Copied
                            {:else}
                                <Copy class="mr-1 size-3" />
                                Copy
                            {/if}
                        </Button>
                    </div>
                </div>
                <p class="bg-muted rounded p-2 text-sm font-medium break-all select-text">
                    {plannedOperation.newApp.id}
                </p>
            </div>

            {#if plannedOperation.newApp.entryPoints.length > 0}
                {#each plannedOperation.newApp.entryPoints as entryPoint, i (`${entryPoint.path}-${i}`)}
                    <div class="space-y-2">
                        <div class="flex items-center justify-between">
                            <div class="flex items-center gap-2">
                                <Play class="size-4" />
                                <span class="text-sm font-medium">
                                    {entryPoint.name} ({entryPoint.executableType})
                                </span>
                            </div>
                            <div class="flex items-center gap-1">
                                <Button
                                    variant="outline"
                                    size="sm"
                                    onclick={() => handleCopy(entryPoint.path, `entry-point-${i}`)}
                                >
                                    {#if copiedIds[`entry-point-${i}`]}
                                        <CheckCircle class="mr-1 size-3 text-green-600" />
                                        Copied
                                    {:else}
                                        <Copy class="mr-1 size-3" />
                                        Copy
                                    {/if}
                                </Button>
                                {#if hasExe}
                                    <Button
                                        variant="outline"
                                        size="sm"
                                        onclick={handleOpenExecutable}
                                    >
                                        <Play class="mr-1 size-3" />
                                        Open
                                    </Button>
                                {/if}
                            </div>
                        </div>
                        <p class="bg-muted rounded p-2 text-sm font-medium break-all select-text">
                            {entryPoint.path}
                        </p>
                    </div>
                {/each}
            {/if}
        </div>
    {/if}
</OperationProgress>
