import { commands, type Preferences } from "$lib/bindings";
import { get, writable } from "svelte/store";

const initialState: Preferences = {
    install_preferences: {
        library_path: "",
        install_scope: "current_user",
        all_users: {
            desktop_shortcut: false,
            registry_key: false,
            start_menu_shortcut: false,
            path_entries: false,
        },
        current_user: {
            desktop_shortcut: false,
            registry_key: false,
            start_menu_shortcut: false,
            path_entries: false,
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
