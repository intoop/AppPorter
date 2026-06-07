import type { InstallDraft, Operation, Task } from "$lib/bindings";
import { derived, writable } from "svelte/store";

export const installConfigDraft = writable<InstallDraft | null>(null);
export const installConfigOpen = writable(false);
export const operationConfirmOpen = writable(false);
export const operationConfirmOperation = writable<Operation | null>(null);
export const operationConfirmTasks = derived(operationConfirmOperation, getOperationTasks);

export function openInstallConfig(draft: InstallDraft) {
    installConfigDraft.set(draft);
    installConfigOpen.set(true);
}

export function openOperationConfirm(operation: Operation) {
    operationConfirmOperation.set(operation);
    operationConfirmOpen.set(true);
}

export function resetOperationConfirm() {
    operationConfirmOpen.set(false);
    operationConfirmOperation.set(null);
}

function getOperationTasks(operation: Operation | null): Task[] {
    if (!operation) {
        return [];
    }
    if ("install" in operation) {
        return operation.install.tasks;
    }
    if ("uninstall" in operation) {
        return operation.uninstall.tasks;
    }
    if ("repair" in operation) {
        return operation.repair.tasks;
    }
    if ("modify" in operation) {
        return operation.modify.tasks;
    }
    return operation.update.tasks;
}
