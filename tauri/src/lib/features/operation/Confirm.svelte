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
    import { commands } from "$lib/bindings";
    import type { Archive, Dir, PathShim, Shortcut, Task, File } from "$lib/bindings";
    import {
        resetOperationConfirm,
        installConfigOpen,
        operationConfirmOperation,
        operationConfirmOpen,
        operationConfirmTasks,
    } from "$lib/stores/operation";

    let confirming = $state(false);

    async function handleConfirm() {
        if (confirming) {
            return;
        }
        confirming = true;
        try {
            const operation = $operationConfirmOperation;
            if (!operation) {
                resetOperationConfirm();
                return;
            }
            resetOperationConfirm();
            installConfigOpen.set(false);
            await commands.executeOperation(operation);
        } finally {
            confirming = false;
        }
    }

    async function handleCancel() {
        if (confirming) {
            return;
        }
        resetOperationConfirm();
    }

    function getTaskIcon(task: Task) {
        if (task === null) return CheckCircle2;
        if ("archive.extract" in task) return ArchiveIcon;
        if ("dir.copy" in task || "dir.move" in task || "dir.delete" in task) return Folder;
        if ("file.copy" in task) return FileIcon;
        if ("pathShim.add" in task || "pathShim.delete" in task) return Terminal;
        if ("registry.create" in task || "registry.remove" in task) return Key;
        if ("shortcut.create" in task || "shortcut.delete" in task) return Link;
        return CheckCircle2;
    }

    function getTaskDescription(task: Task): string {
        if (task === null) {
            return "No operation";
        }
        if ("archive.extract" in task) {
            const t = task as Archive;
            return `Extract archive: ${t["archive.extract"].archivePath} -> ${t["archive.extract"].destinationPath}`;
        }
        if ("dir.copy" in task) {
            const t = task as Dir & {
                "dir.copy": { from: string; to: string };
            };
            return `Copy directory: ${t["dir.copy"].from} → ${t["dir.copy"].to}`;
        }
        if ("dir.move" in task) {
            const t = task as Dir & {
                "dir.move": { from: string; to: string };
            };
            return `Move directory: ${t["dir.move"].from} → ${t["dir.move"].to}`;
        }
        if ("dir.delete" in task) {
            const t = task as Dir & { "dir.delete": { path: string } };
            return `Delete directory: ${t["dir.delete"].path}`;
        }
        if ("file.copy" in task) {
            const t = task as File;
            return `Copy file: ${t["file.copy"].from} → ${t["file.copy"].to}`;
        }
        if ("pathShim.add" in task) {
            const t = task as PathShim & {
                "pathShim.add": { name: string };
            };
            return `Add to PATH: ${t["pathShim.add"].name}`;
        }
        if ("pathShim.delete" in task) {
            const t = task as PathShim & {
                "pathShim.delete": { name: string };
            };
            return `Remove from PATH: ${t["pathShim.delete"].name}`;
        }
        if ("registry.create" in task) {
            return `Create registry key`;
        }
        if ("registry.remove" in task) {
            return `Remove registry key`;
        }
        if ("shortcut.create" in task) {
            const t = task as Shortcut & {
                "shortcut.create": { shortcutName: string };
            };
            return `Create shortcut: ${t["shortcut.create"].shortcutName}`;
        }
        if ("shortcut.delete" in task) {
            const t = task as Shortcut & {
                "shortcut.delete": { shortcutName: string };
            };
            return `Delete shortcut: ${t["shortcut.delete"].shortcutName}`;
        }
        return "Unknown task";
    }

    function getTaskType(task: Task): string {
        if (task === null) return "No Operation";
        if ("archive.extract" in task) return "Extract Archive";
        if ("dir.copy" in task) return "Copy Directory";
        if ("dir.move" in task) return "Move Directory";
        if ("dir.delete" in task) return "Delete Directory";
        if ("file.copy" in task) return "Copy File";
        if ("pathShim.add" in task) return "Add to PATH";
        if ("pathShim.delete" in task) return "Remove from PATH";
        if ("registry.create" in task) return "Create Registry";
        if ("registry.remove" in task) return "Remove Registry";
        if ("shortcut.create" in task) return "Create Shortcut";
        if ("shortcut.delete" in task) return "Delete Shortcut";
        return "Unknown";
    }
</script>

<Dialog.Root bind:open={$operationConfirmOpen}>
    <Dialog.Content class="max-h-[80vh] max-w-3xl">
        <Dialog.Header>
            <Dialog.Title>Confirm Installation</Dialog.Title>
            <Dialog.Description>
                The following operations will be executed. Please review carefully before
                confirming.
            </Dialog.Description>
        </Dialog.Header>

        <div class="overflow-y-auto pr-2" style="max-height: 50vh;">
            <div class="space-y-3">
                {#each $operationConfirmTasks as task, index (index)}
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
                                    <div class="mb-1 flex items-center justify-between">
                                        <h4 class="text-sm font-semibold">
                                            {getTaskType(task)}
                                        </h4>
                                        <span
                                            class="bg-muted text-muted-foreground rounded px-2 py-0.5 text-xs font-medium"
                                        >
                                            Step {index + 1}
                                        </span>
                                    </div>
                                    <p class="text-muted-foreground text-sm break-all">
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
                {$operationConfirmTasks.length} operation{$operationConfirmTasks.length !== 1
                    ? "s"
                    : ""}
            </div>
            <div class="flex gap-2">
                <Button variant="outline" onclick={handleCancel} disabled={confirming}
                    >Cancel</Button
                >
                <Button onclick={handleConfirm} disabled={confirming}>Confirm Install</Button>
            </div>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
