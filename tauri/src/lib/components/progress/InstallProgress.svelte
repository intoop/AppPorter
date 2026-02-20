<script lang="ts">
    import { goto } from "$app/navigation";
    import Progress from "$lib/components/progress/Progress.svelte";
    import OperationConfirmDialog from "$lib/components/progress/OperationConfirmDialog.svelte";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import {
        Archive,
        CheckCircle,
        Copy,
        Folder,
        Home,
        Image,
        Play,
        X,
    } from "@lucide/svelte";
    import { listen, type UnlistenFn } from "@tauri-apps/api/event";
    import {
        commands,
        type EntryInput,
        type JsonValue,
        type Metadata,
        type Task,
        type Forward,
        type InstallOperation,
    } from "$lib/bindings";
    import { isInstalling } from "../../../routes/install/_store";
    interface Props {
        porterIdentifier?: string;
        entryInput?: EntryInput;
        configValues?: Record<string, JsonValue>;
        metadata?: Metadata;
        open: boolean;
    }

    let {
        porterIdentifier,
        entryInput,
        configValues,
        metadata,
        open = $bindable(false),
    }: Props = $props();

    const isPorterInstall = $derived(
        Boolean(porterIdentifier && entryInput && configValues !== undefined),
    );

    interface InstallProgress {
        mode: "determinate" | "indeterminate";
        value: number;
        status: string;
        isFinished: boolean;
        canClose: boolean;
    }

    let showConfirmDialog = $state(false);
    let operationTasks = $state<Task<Forward>[]>([]);
    let plannedOperation = $state<InstallOperation | null>(null);

    async function planInstall() {
        if (!isPorterInstall || !porterIdentifier || !entryInput) {
            return;
        }

        try {
            const operation = await commands.planPorterInstall(
                porterIdentifier,
                entryInput,
                configValues || {},
            );

            if (operation) {
                plannedOperation = operation;
                operationTasks = operation.tasks;
                showConfirmDialog = true;
            } else {
                await install();
            }
        } catch (error) {
            console.error("Failed to plan install:", error);
            progress = {
                mode: "determinate",
                value: 0,
                status: `Failed to plan: ${error}`,
                isFinished: false,
                canClose: true,
            };
        }
    }

    async function install() {
        let unlisten: UnlistenFn | null = null;

        try {
            isInstalling.set(true);
            progress = {
                mode: "indeterminate",
                value: 0,
                status: "Preparing...",
                isFinished: false,
                canClose: false,
            };

            unlisten = await listen<number>("install_progress", (event) => {
                const payload = event.payload;

                if (payload === 0) {
                    progress = {
                        mode: "indeterminate",
                        value: 0,
                        status: "Preparing extraction...",
                        isFinished: false,
                        canClose: false,
                    };
                } else if (payload === 101) {
                    progress = {
                        mode: "determinate",
                        value: 100,
                        status: "Finalizing...",
                        isFinished: false,
                        canClose: false,
                    };
                } else if (payload > 0 && payload <= 100) {
                    progress = {
                        mode: "determinate",
                        value: payload,
                        status: `Extracting... ${payload}%`,
                        isFinished: false,
                        canClose: false,
                    };
                }
            });

            if (plannedOperation) {
                await commands.executeOperation({ install: plannedOperation });
                installResult = plannedOperation;
            }

            progress = {
                mode: "determinate",
                value: 100,
                status: "",
                isFinished: true,
                canClose: true,
            };
        } catch (error) {
            progress = {
                mode: "determinate",
                value: 0,
                status: `Installation failed: ${error}`,
                isFinished: false,
                canClose: true,
            };
            throw error;
        } finally {
            isInstalling.set(false);
            if (unlisten) {
                unlisten();
            }
        }
    }

    let progress = $state<InstallProgress>({
        mode: "indeterminate",
        value: 0,
        status: "",
        isFinished: false,
        canClose: false,
    });

    let installResult = $state<InstallOperation | null>(null);
    let copiedIds = $state<Record<string, boolean>>({});

    let hasExe = $derived(() => {
        if (isPorterInstall) {
            return (
                entryInput?.type === "archive" ||
                entryInput?.type === "dir" ||
                entryInput?.type === "executable"
            );
        }
        return false;
    });

    $effect(() => {
        if (open) {
            handleInstall();
        }
    });

    async function handleInstall() {
        await planInstall();
    }

    function handleConfirmInstall() {
        showConfirmDialog = false;
        install();
    }

    function handleCancelInstall() {
        showConfirmDialog = false;
        open = false;
        goto("/install/home");
    }

    async function handleOpenExecutable() {}

    async function handleOpenInstallFolder() {}

    async function handleCopy(text: string, id: string) {
        await navigator.clipboard.writeText(text);
        copiedIds[id] = true;
        setTimeout(() => {
            copiedIds[id] = false;
        }, 2000);
    }

    function handleClose() {
        open = false;
        goto("/install/home");
    }
</script>

{#if open}
    <div
        class="bg-background fixed inset-0 z-50 flex items-center justify-center"
    >
        <div class="flex h-full w-full flex-col">
            <div class="border-b px-6 py-4">
                <div class="flex items-center gap-2">
                    <span
                        class={progress.isFinished
                            ? "text-green-600"
                            : "text-primary-600"}
                    >
                        {#if progress.isFinished}
                            <CheckCircle class="size-5" />
                        {:else if hasExe()}
                            <Play class="size-5" />
                        {:else}
                            <Archive class="size-5" />
                        {/if}
                    </span>
                    <div>
                        <h2 class="text-lg font-semibold">
                            {hasExe() ? "Installing App" : "Extracting Tool"}
                        </h2>
                        <p class="text-muted-foreground text-sm">
                            {hasExe()
                                ? "Installing application with configurations"
                                : "Extracting files and configuring environment"}
                        </p>
                    </div>
                </div>
            </div>

            <div class="flex-1 overflow-auto p-6">
                <div class="mx-auto max-w-2xl">
                    <Card.Root>
                        <Card.Content class="p-6">
                            <div class="space-y-6">
                                <div class="flex items-center gap-3">
                                    <div
                                        class="bg-muted flex size-12 shrink-0 items-center justify-center overflow-hidden rounded-lg border"
                                    >
                                        {#if metadata?.icon}
                                            <img
                                                src={metadata.icon}
                                                class="size-10 object-contain"
                                                alt="App Icon"
                                            />
                                        {:else if hasExe()}
                                            <Image
                                                class="text-muted-foreground size-8"
                                            />
                                        {/if}
                                    </div>
                                    <div class="min-w-0 flex-1">
                                        <h3 class="text-lg font-semibold">
                                            {metadata?.name || "Application"}
                                        </h3>
                                        <p
                                            class="text-muted-foreground mt-1 text-sm"
                                        >
                                            {metadata?.version || ""}
                                        </p>
                                        {#if metadata?.author}
                                            <p
                                                class="text-muted-foreground mt-0.5 text-sm"
                                            >
                                                {metadata.author}
                                            </p>
                                        {/if}
                                    </div>
                                </div>

                                <Progress
                                    mode={progress.mode}
                                    value={progress.value}
                                    status={progress.status}
                                />

                                {#if progress.isFinished && installResult}
                                    <div class="space-y-4">
                                        <div class="space-y-2">
                                            <div
                                                class="flex items-center justify-between"
                                            >
                                                <div
                                                    class="flex items-center gap-2"
                                                >
                                                    <Folder class="size-4" />
                                                    <span
                                                        class="text-sm font-medium"
                                                        >Install Path</span
                                                    >
                                                </div>
                                                <div
                                                    class="flex items-center gap-1"
                                                >
                                                    <Button
                                                        variant="outline"
                                                        size="sm"
                                                        onclick={() =>
                                                            handleCopy(
                                                                installResult!
                                                                    .library_path,
                                                                "install",
                                                            )}
                                                    >
                                                        {#if copiedIds["install"]}
                                                            <CheckCircle
                                                                class="mr-1 size-3 text-green-600"
                                                            />
                                                            Copied
                                                        {:else}
                                                            <Copy
                                                                class="mr-1 size-3"
                                                            />
                                                            Copy
                                                        {/if}
                                                    </Button>
                                                    <Button
                                                        variant="outline"
                                                        size="sm"
                                                        onclick={handleOpenInstallFolder}
                                                    >
                                                        <Folder
                                                            class="mr-1 size-3"
                                                        />
                                                        Open Folder
                                                    </Button>
                                                </div>
                                            </div>
                                            <p
                                                class="bg-muted rounded p-2 text-sm font-medium break-all select-text"
                                            >
                                                {installResult.library_path}
                                            </p>
                                        </div>

                                        <div class="space-y-2">
                                            <div
                                                class="flex items-center justify-between"
                                            >
                                                <div
                                                    class="flex items-center gap-2"
                                                >
                                                    <Play class="size-4" />
                                                    <span
                                                        class="text-sm font-medium"
                                                        >{installResult.new_app
                                                            .name}
                                                        ID</span
                                                    >
                                                </div>
                                                <div
                                                    class="flex items-center gap-1"
                                                >
                                                    <Button
                                                        variant="outline"
                                                        size="sm"
                                                        onclick={() =>
                                                            handleCopy(
                                                                installResult!
                                                                    .new_app.id,
                                                                "app-id",
                                                            )}
                                                    >
                                                        {#if copiedIds["app-id"]}
                                                            <CheckCircle
                                                                class="mr-1 size-3 text-green-600"
                                                            />
                                                            Copied
                                                        {:else}
                                                            <Copy
                                                                class="mr-1 size-3"
                                                            />
                                                            Copy
                                                        {/if}
                                                    </Button>
                                                </div>
                                            </div>
                                            <p
                                                class="bg-muted rounded p-2 text-sm font-medium break-all select-text"
                                            >
                                                {installResult.new_app.id}
                                            </p>
                                        </div>

                                        {#if installResult.new_app.entry_points.length > 0}
                                            {#each installResult.new_app.entry_points as entryPoint, i (`${entryPoint.path}-${i}`)}
                                                <div class="space-y-2">
                                                    <div
                                                        class="flex items-center justify-between"
                                                    >
                                                        <div
                                                            class="flex items-center gap-2"
                                                        >
                                                            <Play
                                                                class="size-4"
                                                            />
                                                            <span
                                                                class="text-sm font-medium"
                                                                >{entryPoint.name}
                                                                ({entryPoint.executable_type})</span
                                                            >
                                                        </div>
                                                        <div
                                                            class="flex items-center gap-1"
                                                        >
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
                                                                    <Copy
                                                                        class="mr-1 size-3"
                                                                    />
                                                                    Copy
                                                                {/if}
                                                            </Button>
                                                            {#if hasExe()}
                                                                <Button
                                                                    variant="outline"
                                                                    size="sm"
                                                                    onclick={handleOpenExecutable}
                                                                >
                                                                    <Play
                                                                        class="mr-1 size-3"
                                                                    />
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
                            </div>
                        </Card.Content>
                    </Card.Root>
                </div>
            </div>

            <div class="border-t px-6 py-4">
                <div class="flex items-center justify-end">
                    <Button
                        disabled={!progress.canClose}
                        variant={progress.isFinished
                            ? "default"
                            : "destructive"}
                        size="sm"
                        class="w-28"
                        onclick={handleClose}
                    >
                        {#if progress.isFinished}
                            <Home class="mr-2 size-4" />
                            Finish
                        {:else}
                            <X class="mr-2 size-4" />
                            Close
                        {/if}
                    </Button>
                </div>
            </div>
        </div>
    </div>
{/if}

<OperationConfirmDialog
    bind:open={showConfirmDialog}
    tasks={operationTasks}
    onConfirm={handleConfirmInstall}
    onCancel={handleCancelInstall}
/>
