import { writable } from "svelte/store";
import type { Entries, EntryInput, JsonValue, Metadata } from "$lib/bindings";

export type PorterInstallState = {
    porterIdentifier: string;
    entryInput: EntryInput;
    metadata: Metadata;
    entries: Entries;
    selectResults?: Record<string, JsonValue>;
    configValues?: Record<string, JsonValue>;
};

export const installState = writable<PorterInstallState | null>(null);
