<script lang="ts">
    import { goto } from "$app/navigation";
    import OperationProgress from "./Progress.svelte";
    import { Button } from "$lib/components/ui/button";
    import { Archive, CheckCircle, Copy, Folder, Play } from "@lucide/svelte";
    import {
        commands,
        type EntryInput,
        type JsonValue,
        type Metadata,
        type Task,
        type Forward,
        type InstallOperation,
        type Operation,
    } from "$lib/bindings";

    interface Props {
        porterIdentifier: string;
        entryInput: EntryInput;
        selectResults: Record<string, JsonValue>;
        configValues: Record<string, JsonValue>;
        metadata?: Metadata;
        open: boolean;
    }

    let {
        porterIdentifier,
        entryInput,
        selectResults,
        configValues,
        metadata,
        open = $bindable(false),
    }: Props = $props();

    let operationTasks = $state<Task<Forward>[]>([]);
    let plannedOperation = $state<InstallOperation | null>(null);
    let operation = $state<Operation | null>(null);
    let copiedIds = $state<Record<string, boolean>>({});

    const hasExe = $derived(
        entryInput.type === "archive" || entryInput.type === "dir",
    );

    $effect(() => {
        if (open && !plannedOperation) {
            planInstall();
        }
    });

    async function planInstall() {
        try {
            const result = await commands.planPorterInstall(
                porterIdentifier,
                entryInput,
                selectResults,
                configValues,
            );

            if (result) {
                plannedOperation = result;
                operationTasks = result.tasks;
                operation = { install: result };
            }
        } catch (error) {
            console.error("Failed to plan install:", error);
            // Error handling is handled by OperationProgress or parental state if needed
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
        goto("/install/home");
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
                            onclick={() =>
                                handleCopy(
                                    plannedOperation!.library_path,
                                    "install",
                                )}
                        >
                            {#if copiedIds["install"]}
                                <CheckCircle
                                    class="mr-1 size-3 text-green-600"
                                />
                                Copied
                            {:else}
                                <Copy class="mr-1 size-3" />
                                Copy
                            {/if}
                        </Button>
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={handleOpenInstallFolder}
                        >
                            <Folder class="mr-1 size-3" />
                            Open Folder
                        </Button>
                    </div>
                </div>
                <p
                    class="bg-muted rounded p-2 text-sm font-medium break-all select-text"
                >
                    {plannedOperation.library_path}
                </p>
            </div>

            <div class="space-y-2">
                <div class="flex items-center justify-between">
                    <div class="flex items-center gap-2">
                        <Play class="size-4" />
                        <span class="text-sm font-medium"
                            >{plannedOperation.new_app.name} ID</span
                        >
                    </div>
                    <div class="flex items-center gap-1">
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={() =>
                                handleCopy(
                                    plannedOperation!.new_app.id,
                                    "app-id",
                                )}
                        >
                            {#if copiedIds["app-id"]}
                                <CheckCircle
                                    class="mr-1 size-3 text-green-600"
                                />
                                Copied
                            {:else}
                                <Copy class="mr-1 size-3" />
                                Copy
                            {/if}
                        </Button>
                    </div>
                </div>
                <p
                    class="bg-muted rounded p-2 text-sm font-medium break-all select-text"
                >
                    {plannedOperation.new_app.id}
                </p>
            </div>

            {#if plannedOperation.new_app.entry_points.length > 0}
                {#each plannedOperation.new_app.entry_points as entryPoint, i (`${entryPoint.path}-${i}`)}
                    <div class="space-y-2">
                        <div class="flex items-center justify-between">
                            <div class="flex items-center gap-2">
                                <Play class="size-4" />
                                <span class="text-sm font-medium">
                                    {entryPoint.name} ({entryPoint.executable_type})
                                </span>
                            </div>
                            <div class="flex items-center gap-1">
                                <Button
                                    variant="outline"
                                    size="sm"
                                    onclick={() =>
                                        handleCopy(
                                            entryPoint.path,
                                            `entry-point-${i}`,
                                        )}
                                >
                                    {#if copiedIds[`entry-point-${i}`]}
                                        <CheckCircle
                                            class="mr-1 size-3 text-green-600"
                                        />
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
                        <p
                            class="bg-muted rounded p-2 text-sm font-medium break-all select-text"
                        >
                            {entryPoint.path}
                        </p>
                    </div>
                {/each}
            {/if}
        </div>
    {/if}
</OperationProgress>
