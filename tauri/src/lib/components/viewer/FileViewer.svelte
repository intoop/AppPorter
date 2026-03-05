<script lang="ts">
    import { commands, type FileTreeNode } from "$lib/bindings";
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
    let scrollTop = $state(0);
    let viewportHeight = $state(0);
    let loadVersion = 0;

    const ITEM_HEIGHT = 32;
    const OVERSCAN = 12;

    function getExtension(name: string): string {
        return name.split(".").pop()?.toLowerCase() ?? "";
    }

    function normalizeExtensionRule(ext: string): string {
        const value = ext.trim().toLowerCase();
        if (!value) {
            return "";
        }
        if (value === "*") {
            return "*";
        }
        if (value.startsWith("*.")) {
            return value.slice(2);
        }
        if (value.startsWith(".")) {
            return value.slice(1);
        }
        return value;
    }

    async function loadFileTree(currentPath: string, version: number) {
        status = "loading";
        try {
            const tree = await commands.buildFileTree(currentPath, "");
            if (version !== loadVersion) {
                return;
            }
            fileTree = tree;
            status = "ready";
        } catch (err) {
            if (version !== loadVersion) {
                return;
            }
            status = "error";
            fileTree = [];
            console.error(err);
            showError(err);
        }
    }

    function collectVisibleNodes(
        nodes: FileTreeNode[],
        folderOnlyMode: boolean,
        extensionFilterSet: Set<string>,
    ): FileTreeNode[] {
        const result: FileTreeNode[] = [];

        const shouldIncludeNode = (node: FileTreeNode): boolean => {
            if (folderOnlyMode && node.node_type !== "directory") {
                return false;
            }

            if (
                extensionFilterSet.size === 0 ||
                extensionFilterSet.has("*") ||
                node.node_type === "directory"
            ) {
                return true;
            }

            return extensionFilterSet.has(getExtension(node.name));
        };

        const walk = (items: FileTreeNode[]) => {
            for (const item of items) {
                if (shouldIncludeNode(item)) {
                    result.push(item);
                }

                if (
                    item.node_type === "directory" &&
                    item.expanded &&
                    item.children &&
                    item.children.length > 0
                ) {
                    walk(item.children);
                }
            }
        };
        walk(nodes);
        return result;
    }

    function toggleNodeExpansionInPlace(
        nodes: FileTreeNode[],
        targetKey: string,
    ): boolean {
        for (const node of nodes) {
            if (node.key === targetKey) {
                node.expanded = !node.expanded;
                return true;
            }
            if (
                node.children &&
                node.children.length > 0 &&
                toggleNodeExpansionInPlace(node.children, targetKey)
            ) {
                return true;
            }
        }
        return false;
    }

    $effect(() => {
        const currentPath = path;
        loadVersion += 1;
        scrollTop = 0;
        void loadFileTree(currentPath, loadVersion);
    });

    const normalizedFilterExtensions = $derived(
        (filterExtensions ?? [])
            .map(normalizeExtensionRule)
            .filter((ext) => ext.length > 0),
    );
    const filterExtensionSet = $derived(new Set(normalizedFilterExtensions));
    const normalizedSelectExtensions = $derived(
        (selectExtensions ?? [])
            .map(normalizeExtensionRule)
            .filter((ext) => ext.length > 0),
    );
    const selectExtensionSet = $derived(new Set(normalizedSelectExtensions));

    const hasData = $derived(fileTree?.length > 0);
    const isEmpty = $derived(
        status === "ready" && (!fileTree || fileTree.length === 0),
    );
    const visibleNodes = $derived(
        collectVisibleNodes(fileTree, Boolean(folderOnly), filterExtensionSet),
    );
    const totalHeight = $derived(visibleNodes.length * ITEM_HEIGHT);
    const startIndex = $derived(
        Math.max(0, Math.floor(scrollTop / ITEM_HEIGHT) - OVERSCAN),
    );
    const endIndex = $derived(
        Math.min(
            visibleNodes.length,
            Math.ceil((scrollTop + viewportHeight) / ITEM_HEIGHT) + OVERSCAN,
        ),
    );
    const windowNodes = $derived(visibleNodes.slice(startIndex, endIndex));
    const offsetY = $derived(startIndex * ITEM_HEIGHT);

    function canSelectNode(node: FileTreeNode): boolean {
        if (node.node_type === "directory") {
            return true;
        }

        if (selectExtensionSet.size === 0 || selectExtensionSet.has("*")) {
            return true;
        }

        return selectExtensionSet.has(getExtension(node.name));
    }

    function handleToggleNode(node: FileTreeNode) {
        if (toggleNodeExpansionInPlace(fileTree, node.key)) {
            fileTree = [...fileTree];
        }
    }

    function handleScroll(event: Event) {
        const target = event.currentTarget as HTMLDivElement;
        scrollTop = target.scrollTop;
    }

    function handleSelectNode(node: FileTreeNode) {
        if (node.node_type === "directory") {
            selectedPath = node.path;
            handleToggleNode(node);
            return;
        }

        if (!canSelectNode(node)) {
            return;
        }

        selectedPath = node.path;
    }
</script>

<Card.Root class="flex h-full min-h-0 flex-col p-0">
    <Card.Content class="relative h-full min-h-0 flex-1 overflow-hidden p-0">
        {#if hasData && !isEmpty}
            <div
                class="h-full overflow-auto p-4"
                onscroll={handleScroll}
                bind:clientHeight={viewportHeight}
            >
                <div style="height: {totalHeight}px; position: relative;">
                    <div style="transform: translateY({offsetY}px);">
                        {#each windowNodes as node (node.key)}
                            <div
                                class="w-full"
                                style="height: {ITEM_HEIGHT}px;"
                            >
                                <button
                                    type="button"
                                    class={cn(
                                        "flex h-8 w-full items-center justify-start rounded-md px-2 text-left text-sm font-medium transition-colors duration-150 outline-none",
                                        selectedPath === node.path
                                            ? "bg-primary text-primary-foreground"
                                            : "hover:bg-muted",
                                        !canSelectNode(node) &&
                                            node.node_type !== "directory"
                                            ? "cursor-not-allowed opacity-50"
                                            : "",
                                    )}
                                    style="padding-left: {Number(node.level) *
                                        16 +
                                        4}px"
                                    onclick={() => handleSelectNode(node)}
                                    disabled={!canSelectNode(node)}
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
                                                <FolderOpen class="h-4 w-4" />
                                            {:else}
                                                <Folder class="h-4 w-4" />
                                            {/if}
                                        {:else}
                                            <File class="h-4 w-4" />
                                        {/if}
                                    </span>

                                    <span
                                        class="max-w-[50vw] flex-1 truncate overflow-hidden text-sm text-ellipsis whitespace-nowrap"
                                        >{node.name}</span
                                    >
                                </button>
                            </div>
                        {/each}
                    </div>
                </div>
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
                    <span class="text-sm">Error</span>
                </div>
            </div>
        {/if}
    </Card.Content>
</Card.Root>
