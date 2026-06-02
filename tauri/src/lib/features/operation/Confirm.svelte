<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import * as Dialog from "$lib/components/ui/dialog";
    import * as Item from "$lib/components/ui/item";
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
    import type { Operation, Task } from "$lib/bindings";
    import type { LucideIcon } from "@lucide/svelte";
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

    function getOperationName(operation: Operation | null): string {
        if (!operation) return "Operation";
        if ("install" in operation) return "Installation";
        if ("uninstall" in operation) return "Uninstallation";
        if ("repair" in operation) return "Repair";
        if ("modify" in operation) return "Modification";
        return "Update";
    }

    function getTaskIcon(task: Task): LucideIcon {
        if ("archive.extract" in task) return ArchiveIcon;
        if ("dir.copy" in task || "dir.move" in task || "dir.delete" in task) return Folder;
        if ("file.copy" in task) return FileIcon;
        if ("pathShim.add" in task || "pathShim.delete" in task) return Terminal;
        if ("registry.create" in task || "registry.remove" in task) return Key;
        if ("shortcut.create" in task || "shortcut.delete" in task) return Link;
        return CheckCircle2;
    }

    function getTaskDescription(task: Task): string {
        if ("archive.extract" in task) {
            return `Extract archive: ${task["archive.extract"].archivePath} -> ${task["archive.extract"].destinationPath}`;
        }
        if ("dir.copy" in task) {
            return `Copy directory: ${task["dir.copy"].from} -> ${task["dir.copy"].to}`;
        }
        if ("dir.move" in task) {
            return `Move directory: ${task["dir.move"].from} -> ${task["dir.move"].to}`;
        }
        if ("dir.delete" in task) {
            return `Delete directory: ${task["dir.delete"].path}`;
        }
        if ("file.copy" in task) {
            return `Copy file: ${task["file.copy"].from} -> ${task["file.copy"].to}`;
        }
        if ("pathShim.add" in task) {
            return `Add to PATH: ${task["pathShim.add"].name}`;
        }
        if ("pathShim.delete" in task) {
            return `Remove from PATH: ${task["pathShim.delete"].name}`;
        }
        if ("registry.create" in task) {
            return `Create registry key`;
        }
        if ("registry.remove" in task) {
            return `Remove registry key`;
        }
        if ("shortcut.create" in task) {
            return `Create shortcut: ${task["shortcut.create"].shortcutName}`;
        }
        if ("shortcut.delete" in task) {
            return `Delete shortcut: ${task["shortcut.delete"].shortcutName}`;
        }
        return "Unknown task";
    }

    function getTaskType(task: Task): string {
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
    <Dialog.Content class="max-w-3xl">
        <Dialog.Header>
            <Dialog.Title>Confirm {getOperationName($operationConfirmOperation)}</Dialog.Title>
            <Dialog.Description>
                The following operations will be executed. Please review carefully before
                confirming.
            </Dialog.Description>
        </Dialog.Header>

        <div class="overflow-y-auto pr-2" style="max-height: 50vh;">
            <Item.Group>
                {#each $operationConfirmTasks as task, index (index)}
                    {@const Icon = getTaskIcon(task)}
                    <Item.Root variant="outline">
                        <Item.Media
                            class="bg-primary/10 text-primary size-8 rounded"
                            variant="icon"
                        >
                            <Icon class="size-4" />
                        </Item.Media>
                        <Item.Content class="min-w-0">
                            <Item.Title>{getTaskType(task)}</Item.Title>
                            <Item.Description class="break-all line-clamp-none">
                                {getTaskDescription(task)}
                            </Item.Description>
                        </Item.Content>
                        <Item.Actions>
                            <span
                                class="bg-muted text-muted-foreground rounded px-2 py-0.5 text-xs font-medium"
                            >
                                Step {index + 1}
                            </span>
                        </Item.Actions>
                    </Item.Root>
                {/each}
            </Item.Group>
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
                <Button onclick={handleConfirm} disabled={confirming}>Confirm</Button>
            </div>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
