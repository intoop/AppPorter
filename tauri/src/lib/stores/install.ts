import { get, writable } from "svelte/store";
import type { Entries, EntryInput, JsonValue, Metadata } from "$lib/bindings";

export type PorterInstallState = {
    porterIdentifier: string;
    entryInput: EntryInput;
    metadata: Metadata;
    entries: Entries;
    selectResults?: Record<string, JsonValue>;
    configValues?: Record<string, JsonValue>;
};

export type InstallQueueSession = PorterInstallState & {
    id: string;
    sourceLabel: string;
    createdAt: number;
};

export const installState = writable<PorterInstallState | null>(null);

export const installQueue = writable<InstallQueueSession[]>([]);
export const activeInstallQueueSessionId = writable<string | null>(null);

function createInstallQueueId() {
    if (globalThis.crypto?.randomUUID) {
        return globalThis.crypto.randomUUID();
    }

    return `${Date.now()}-${Math.random().toString(36).slice(2)}`;
}

export const installQueueService = {
    add(session: PorterInstallState, sourceLabel: string) {
        const queuedSession: InstallQueueSession = {
            ...session,
            id: createInstallQueueId(),
            sourceLabel,
            createdAt: Date.now(),
        };

        installQueue.update((sessions) => [...sessions, queuedSession]);
        activeInstallQueueSessionId.set(queuedSession.id);
        installState.set(session);

        return queuedSession;
    },
    remove(id: string) {
        installQueue.update((sessions) => sessions.filter((session) => session.id !== id));

        if (get(activeInstallQueueSessionId) === id) {
            const nextSession = get(installQueue).at(-1) ?? null;
            activeInstallQueueSessionId.set(nextSession?.id ?? null);
            installState.set(nextSession ? toPorterInstallState(nextSession) : null);
        }
    },
    activate(id: string) {
        const session = get(installQueue).find((item) => item.id === id);
        if (!session) {
            return null;
        }

        activeInstallQueueSessionId.set(session.id);
        installState.set(toPorterInstallState(session));

        return session;
    },
};

function toPorterInstallState({
    porterIdentifier,
    entryInput,
    metadata,
    entries,
    selectResults,
    configValues,
}: InstallQueueSession): PorterInstallState {
    return {
        porterIdentifier,
        entryInput,
        metadata,
        entries,
        selectResults,
        configValues,
    };
}
