<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import * as Dialog from "$lib/components/ui/dialog";
    import * as Card from "$lib/components/ui/card";
    import {
        Archive as ArchiveIcon,
        Folder,
        File as FileIcon,
        Terminal,
        Key,
        Link,
        CheckCircle2,
    } from "@lucide/svelte";
    import type {
        Archive,
        Dir,
        PathShim,
        Shortcut,
        Task,
        File,
        Forward,
    } from "$lib/bindings";

    interface Props {
        open: boolean;
        tasks: Task<Forward>[];
        onConfirm: () => void;
        onCancel: () => void;
    }

    let { open = $bindable(), tasks, onConfirm, onCancel }: Props = $props();

    function getTaskIcon(task: Task<Forward>) {
        if ("archive.extract" in task) return ArchiveIcon;
        if ("dir.copy" in task || "dir.move" in task || "dir.delete" in task)
            return Folder;
        if ("file.copy" in task) return FileIcon;
        if ("path_shim.add" in task || "path_shim.delete" in task)
            return Terminal;
        if ("registry.create" in task || "registry.remove" in task) return Key;
        if ("shortcut.create" in task || "shortcut.delete" in task) return Link;
        return CheckCircle2;
    }

    function getTaskDescription(task: Task<Forward>): string {
        if ("archive.extract" in task) {
            const t = task as Archive<Forward>;
            return `Extract archive: ${t["archive.extract"].archive_path} → ${t["archive.extract"].destination_path}`;
        }
        if ("dir.copy" in task) {
            const t = task as Dir<Forward> & {
                "dir.copy": { from: string; to: string };
            };
            return `Copy directory: ${t["dir.copy"].from} → ${t["dir.copy"].to}`;
        }
        if ("dir.move" in task) {
            const t = task as Dir<Forward> & {
                "dir.move": { from: string; to: string };
            };
            return `Move directory: ${t["dir.move"].from} → ${t["dir.move"].to}`;
        }
        if ("dir.delete" in task) {
            const t = task as Dir<Forward> & { "dir.delete": { path: string } };
            return `Delete directory: ${t["dir.delete"].path}`;
        }
        if ("file.copy" in task) {
            const t = task as File<Forward>;
            return `Copy file: ${t["file.copy"].from} → ${t["file.copy"].to}`;
        }
        if ("path_shim.add" in task) {
            const t = task as PathShim<Forward> & {
                "path_shim.add": { name: string };
            };
            return `Add to PATH: ${t["path_shim.add"].name}`;
        }
        if ("path_shim.delete" in task) {
            const t = task as PathShim<Forward> & {
                "path_shim.delete": { name: string };
            };
            return `Remove from PATH: ${t["path_shim.delete"].name}`;
        }
        if ("registry.create" in task) {
            return `Create registry key`;
        }
        if ("registry.remove" in task) {
            return `Remove registry key`;
        }
        if ("shortcut.create" in task) {
            const t = task as Shortcut<Forward> & {
                "shortcut.create": { shortcut_name: string };
            };
            return `Create shortcut: ${t["shortcut.create"].shortcut_name}`;
        }
        if ("shortcut.delete" in task) {
            const t = task as Shortcut<Forward> & {
                "shortcut.delete": { shortcut_name: string };
            };
            return `Delete shortcut: ${t["shortcut.delete"].shortcut_name}`;
        }
        return "Unknown task";
    }

    function getTaskType(task: Task<Forward>): string {
        if ("archive.extract" in task) return "Extract Archive";
        if ("dir.copy" in task) return "Copy Directory";
        if ("dir.move" in task) return "Move Directory";
        if ("dir.delete" in task) return "Delete Directory";
        if ("file.copy" in task) return "Copy File";
        if ("path_shim.add" in task) return "Add to PATH";
        if ("path_shim.delete" in task) return "Remove from PATH";
        if ("registry.create" in task) return "Create Registry";
        if ("registry.remove" in task) return "Remove Registry";
        if ("shortcut.create" in task) return "Create Shortcut";
        if ("shortcut.delete" in task) return "Delete Shortcut";
        return "Unknown";
    }
</script>

<Dialog.Root bind:open>
    <Dialog.Content class="max-h-[80vh] max-w-3xl">
        <Dialog.Header>
            <Dialog.Title>Confirm Installation</Dialog.Title>
            <Dialog.Description>
                The following operations will be executed. Please review
                carefully before confirming.
            </Dialog.Description>
        </Dialog.Header>

        <div class="overflow-y-auto pr-2" style="max-height: 50vh;">
            <div class="space-y-3">
                {#each tasks as task, index (index)}
                    {@const Icon = getTaskIcon(task)}
                    <Card.Root>
                        <Card.Content class="p-4">
                            <div class="flex items-start gap-3">
                                <div
                                    class="bg-primary/10 text-primary flex size-8 shrink-0 items-center justify-center rounded"
                                >
                                    <Icon class="size-4" />
                                </div>
                                <div class="min-w-0 flex-1">
                                    <div
                                        class="mb-1 flex items-center justify-between"
                                    >
                                        <h4 class="text-sm font-semibold">
                                            {getTaskType(task)}
                                        </h4>
                                        <span
                                            class="bg-muted text-muted-foreground rounded px-2 py-0.5 text-xs font-medium"
                                        >
                                            Step {index + 1}
                                        </span>
                                    </div>
                                    <p
                                        class="text-muted-foreground text-sm break-all"
                                    >
                                        {getTaskDescription(task)}
                                    </p>
                                </div>
                            </div>
                        </Card.Content>
                    </Card.Root>
                {/each}
            </div>
        </div>

        <Dialog.Footer class="flex items-center justify-between pt-4">
            <div class="text-muted-foreground text-sm">
                {tasks.length} operation{tasks.length !== 1 ? "s" : ""}
            </div>
            <div class="flex gap-2">
                <Button variant="outline" onclick={onCancel}>Cancel</Button>
                <Button onclick={onConfirm}>Confirm Install</Button>
            </div>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
