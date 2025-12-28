<script lang="ts">
    import { commands, type FileTreeNode } from "$lib/bindings";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { cn } from "$lib/utils";
    import { showError } from "$lib/utils/error";
    import {
        ChevronDown,
        ChevronRight,
        File,
        Folder,
        FolderOpen,
        Loader2,
        X,
    } from "@lucide/svelte";

    interface Props {
        path: string;
        folderOnly?: boolean;
        filterExtensions?: string[];
        selectExtensions?: string[];
        selectedPath: string;
    }

    let {
        path,
        folderOnly,
        filterExtensions,
        selectExtensions,
        selectedPath = $bindable(""),
    }: Props = $props();

    let status = $state<"ready" | "loading" | "error">("loading");
    let fileTree = $state<FileTreeNode[]>([]);
    let flattenedTree = $state<FileTreeNode[]>([]);

    async function loadFileTree() {
        status = "loading";
        try {
            fileTree = await commands.buildFileTree(path, "");
            status = "ready";
        } catch (err) {
            status = "error";
            fileTree = [];
            console.error(err);
            showError(err);
        }
    }

    async function updateFlattenedTree() {
        if (!fileTree || fileTree.length === 0) {
            flattenedTree = [];
            return;
        }
        try {
            const result = await commands.flattenTree(fileTree);
            flattenedTree = result as FileTreeNode[];
        } catch (err) {
            flattenedTree = [];
            console.error(err);
            showError(err);
        }
    }

    $effect(() => {
        loadFileTree();
    });

    $effect(() => {
        updateFlattenedTree();
    });

    const hasData = $derived(fileTree?.length > 0);
    const isEmpty = $derived(
        status === "ready" && (!fileTree || fileTree.length === 0),
    );

    function shouldShowNode(node: FileTreeNode): boolean {
        if (folderOnly && node.node_type !== "directory") {
            return false;
        }

        if (filterExtensions && filterExtensions.length > 0) {
            if (node.node_type === "directory") {
                return true;
            }
            const fileExtension =
                node.name.split(".").pop()?.toLowerCase() || "";
            return filterExtensions.includes(fileExtension);
        }

        return true;
    }

    function handleToggleNode(node: FileTreeNode) {
        async function toggleNodeExpansion() {
            try {
                const result = await commands.toggleNodeExpansion(
                    fileTree,
                    node.key,
                );
                fileTree = result as FileTreeNode[];
            } catch (err) {
                console.error(err);
                showError(err);
            }
        }
        toggleNodeExpansion();
    }

    function handleSelectNode(node: FileTreeNode) {
        if (!selectExtensions) {
            return;
        }
        if (node.node_type === "directory") {
            if (folderOnly || selectExtensions.includes("#")) {
                selectedPath = node.path;
            }
            handleToggleNode(node);
        } else {
            if (selectExtensions.includes("*")) {
                selectedPath = node.path;
            } else {
                const fileExtension =
                    node.name.split(".").pop()?.toLowerCase() || "";
                if (selectExtensions.includes(fileExtension)) {
                    selectedPath = node.path;
                }
            }
        }
    }
</script>

<Card.Root class="flex h-full min-h-0 flex-col p-0">
    <Card.Content class="relative h-full min-h-0 flex-1 overflow-hidden p-0">
        {#if hasData && !isEmpty}
            <div class="h-full overflow-auto p-4">
                {#each flattenedTree as node (node.key)}
                    {#if shouldShowNode(node)}
                        <div class="w-full">
                            <Button
                                variant="ghost"
                                size="sm"
                                class={cn(
                                    "flex h-8 w-full items-center justify-start rounded-md px-2 text-left transition-colors duration-150",
                                    selectedPath === node.path
                                        ? "bg-primary/60"
                                        : "hover:bg-muted",
                                )}
                                style="padding-left: {Number(node.level) * 16 +
                                    4}px"
                                onclick={() => handleSelectNode(node)}
                                title={node.path}
                            >
                                {#if node.node_type === "directory" && node.has_children}
                                    <span
                                        class="mr-2 flex h-4 w-4 items-center justify-center"
                                    >
                                        {#if node.expanded}
                                            <ChevronDown class="h-4 w-4" />
                                        {:else}
                                            <ChevronRight class="h-4 w-4" />
                                        {/if}
                                    </span>
                                {:else}
                                    <span class="mr-2 h-4 w-4"></span>
                                {/if}

                                <span
                                    class="mr-2 flex h-4 w-4 items-center justify-center"
                                >
                                    {#if node.node_type === "directory"}
                                        {#if node.expanded}
                                            <FolderOpen class={"h-4 w-4"} />
                                        {:else}
                                            <Folder class={"h-4 w-4"} />
                                        {/if}
                                    {:else}
                                        <File class={"h-4 w-4"} />
                                    {/if}
                                </span>

                                <span
                                    class="max-w-[50vw] flex-1 truncate overflow-hidden text-sm text-ellipsis whitespace-nowrap"
                                    >{node.name}</span
                                >
                            </Button>
                        </div>
                    {/if}
                {/each}
            </div>
        {/if}

        {#if status === "loading"}
            <div class="absolute inset-0 flex items-center justify-center">
                <div class="flex items-center gap-2">
                    <Loader2 class="h-4 w-4 animate-spin" />
                    <span class="text-sm">Loading...</span>
                </div>
            </div>
        {/if}

        {#if status === "ready" && (!hasData || isEmpty)}
            <div class="absolute inset-0 flex items-center justify-center">
                <div class="flex flex-col items-center gap-2">
                    <FolderOpen class="h-8 w-8 opacity-50" />
                    <span class="text-sm opacity-75">No files found</span>
                </div>
            </div>
        {/if}

        {#if status === "error"}
            <div class="absolute inset-0 flex items-center justify-center">
                <div class="flex flex-col items-center gap-2">
                    <X class="text-destructive h-8 w-8" />
                    <span class="text-sm">{"Error"}</span>
                </div>
            </div>
        {/if}
    </Card.Content>
</Card.Root>
