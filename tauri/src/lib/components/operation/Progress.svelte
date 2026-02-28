<script lang="ts">
    import Progress from "$lib/components/app/Progress.svelte";
    import OperationConfirmDialog from "$lib/components/operation/Confirm.svelte";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { CheckCircle, Home, Image, X, Loader2 } from "@lucide/svelte";
    import { listen, type UnlistenFn } from "@tauri-apps/api/event";
    import {
        commands,
        type Metadata,
        type Task,
        type Forward,
        type Operation,
    } from "$lib/bindings";
    import { isInstalling } from "../../../routes/install/_store";
    import type { Snippet } from "svelte";

    interface Props {
        metadata?: Metadata;
        open: boolean;
        operation: Operation | null;
        tasks: Task<Forward>[];
        title: string;
        description: string;
        icon?: Snippet;
        children?: Snippet;
        onClose: () => void;
        onFinish?: () => void;
    }

    let {
        metadata,
        open = $bindable(false),
        operation,
        tasks,
        title,
        description,
        icon,
        children,
        onClose,
        onFinish,
    }: Props = $props();

    interface OperationProgress {
        mode: "determinate" | "indeterminate";
        value: number;
        status: string;
        isFinished: boolean;
        canClose: boolean;
        error: string | null;
    }

    let showConfirmDialog = $state(false);
    let progress = $state<OperationProgress>({
        mode: "indeterminate",
        value: 0,
        status: "",
        isFinished: false,
        canClose: false,
        error: null,
    });

    $effect(() => {
        if (
            open &&
            tasks.length > 0 &&
            !progress.isFinished &&
            !showConfirmDialog &&
            !progress.error
        ) {
            showConfirmDialog = true;
        }
    });

    async function execute() {
        if (!operation) return;

        let unlisten: UnlistenFn | null = null;

        try {
            isInstalling.set(true);
            progress = {
                mode: "indeterminate",
                value: 0,
                status: "Preparing...",
                isFinished: false,
                canClose: false,
                error: null,
            };

            unlisten = await listen<number>("install_progress", (event) => {
                const payload = event.payload;

                if (payload === 0) {
                    progress.status = "Preparing...";
                } else if (payload === 101) {
                    progress.mode = "determinate";
                    progress.value = 100;
                    progress.status = "Finalizing...";
                } else if (payload > 0 && payload <= 100) {
                    progress.mode = "determinate";
                    progress.value = payload;
                    progress.status = `Processing... ${payload}%`;
                }
            });

            await commands.executeOperation(operation);

            progress = {
                mode: "determinate",
                value: 100,
                status: "Completed successfully",
                isFinished: true,
                canClose: true,
                error: null,
            };
        } catch (error) {
            progress = {
                mode: "determinate",
                value: 0,
                status: `Operation failed: ${error}`,
                isFinished: false,
                canClose: true,
                error: String(error),
            };
        } finally {
            isInstalling.set(false);
            if (unlisten) {
                unlisten();
            }
        }
    }

    function handleConfirm() {
        showConfirmDialog = false;
        execute();
    }

    function handleCancel() {
        showConfirmDialog = false;
        open = false;
        onClose();
    }

    function handleClose() {
        open = false;
        if (progress.isFinished && onFinish) {
            onFinish();
        } else {
            onClose();
        }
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
                            : progress.error
                              ? "text-destructive"
                              : "text-primary-600"}
                    >
                        {#if progress.isFinished}
                            <CheckCircle class="size-5" />
                        {:else if progress.error}
                            <X class="size-5" />
                        {:else if icon}
                            {@render icon()}
                        {:else}
                            <Loader2 class="size-5 animate-spin" />
                        {/if}
                    </span>
                    <div>
                        <h2 class="text-lg font-semibold">
                            {title}
                        </h2>
                        <p class="text-muted-foreground text-sm">
                            {description}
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
                                        {:else}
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

                                {#if progress.isFinished && children}
                                    {@render children()}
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
    {tasks}
    onConfirm={handleConfirm}
    onCancel={handleCancel}
/>
