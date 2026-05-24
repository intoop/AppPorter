import { commands, type Preferences } from "$lib/bindings";
import { get, writable } from "svelte/store";

const initialState: Preferences = {
    installPreferences: {
        scope: "currentUser",
        allUsers: {
            installPath: "",
            desktopShortcut: false,
            registryKey: false,
            startMenuShortcut: false,
            pathEntries: false,
        },
        currentUser: {
            installPath: "",
            desktopShortcut: false,
            registryKey: false,
            startMenuShortcut: false,
            pathEntries: false,
        },
    },
};

const preferencesStore = writable<Preferences>(initialState);

export const preferences = {
    subscribe: preferencesStore.subscribe,
    update: preferencesStore.update,
    set: preferencesStore.set,

    async load() {
        preferencesStore.set(await commands.readPreferences());
    },

    async save() {
        await commands.savePreferences(get(preferencesStore));
    },
};
