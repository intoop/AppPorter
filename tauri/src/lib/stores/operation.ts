import type { InstallDraft } from "$lib/bindings";
import { writable } from "svelte/store";

export const installConfigDraft = writable<InstallDraft | null>(null);
export const installConfigOpen = writable(false);

export function openInstallConfig(draft: InstallDraft) {
    installConfigDraft.set(draft);
    installConfigOpen.set(true);
}
