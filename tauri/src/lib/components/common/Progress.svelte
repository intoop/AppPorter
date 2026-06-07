<script lang="ts">
    import { Progress as ProgressBar } from "$lib/components/ui/progress/index.js";
    import { Button } from "$lib/components/ui/button";
    import * as Sheet from "$lib/components/ui/sheet/index.js";
    import { CheckCircle, Home, Image, X, Loader2 } from "@lucide/svelte";
    import { listen, type UnlistenFn } from "@tauri-apps/api/event";
    import { commands, type Metadata, type Task, type Operation } from "$lib/bindings";
    import type { Snippet } from "svelte";

    interface Props {
        metadata?: Metadata;
        open: boolean;
        operation: Operation | null;
        tasks: Task[];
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

    let progress = $state<OperationProgress>({
        mode: "indeterminate",
        value: 0,
        status: "",
        isFinished: false,
        canClose: false,
        error: null,
    });
    let operationStarted = $state(false);

    $effect(() => {
        if (!open) {
            operationStarted = false;
            return;
        }
        if (tasks.length > 0 && !operationStarted && !progress.isFinished && !progress.error) {
            operationStarted = true;
            void execute();
        }
    });

    async function execute() {
        if (!operation) return;

        let unlisten: UnlistenFn | null = null;

        try {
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
            if (unlisten) {
                unlisten();
            }
        }
    }

    function handleCancel() {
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

    function preventSheetDismiss(event: Event) {
        event.preventDefault();
    }
</script>

<Sheet.Root bind:open>
    <Sheet.Content
        side="bottom"
        class="h-[95vh] gap-0"
        showCloseButton={false}
        onInteractOutside={preventSheetDismiss}
        onEscapeKeydown={preventSheetDismiss}
    >
        <div class="flex min-h-0 flex-1 flex-col">
            <Sheet.Header class="shrink-0 border-b px-6 py-4 pr-12">
                <Sheet.Title class="flex items-center gap-2">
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
                    {title}
                </Sheet.Title>
                <Sheet.Description>{description}</Sheet.Description>
            </Sheet.Header>

            <div class="min-h-0 flex-1 overflow-auto p-6">
                <div class="mx-auto max-w-2xl">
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
                                    <Image class="text-muted-foreground size-8" />
                                {/if}
                            </div>
                            <div class="min-w-0 flex-1">
                                <h3 class="text-lg font-semibold">
                                    {metadata?.name || "Application"}
                                </h3>
                                <p class="text-muted-foreground mt-1 text-sm">
                                    {metadata?.version || ""}
                                </p>
                                {#if metadata?.author}
                                    <p class="text-muted-foreground mt-0.5 text-sm">
                                        {metadata.author}
                                    </p>
                                {/if}
                            </div>
                        </div>

                        <div class="space-y-3">
                            {#if progress.status}
                                <p class="text-muted-foreground text-sm">
                                    {progress.status}
                                </p>
                            {/if}
                            <ProgressBar
                                value={progress.mode === "determinate" ? progress.value : undefined}
                                max={100}
                                class="h-2"
                            />
                        </div>

                        {#if progress.isFinished && children}
                            {@render children()}
                        {/if}
                    </div>
                </div>
            </div>

            <Sheet.Footer class="shrink-0 border-t px-6 py-4 sm:flex-row sm:justify-end">
                <Button
                    disabled={!progress.canClose}
                    variant={progress.isFinished ? "default" : "destructive"}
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
            </Sheet.Footer>
        </div>
    </Sheet.Content>
</Sheet.Root>
