import { commands, type Settings } from "$lib/bindings";
import { setMode } from "mode-watcher";
import { get, writable } from "svelte/store";

const initialState: Settings = {
    first_run: true,
    language: "en",
    theme: "system",
    minimize_to_tray_on_close: false,
    context_menu: false,
    auto_startup: false,
    color: "",
    run_as_admin: false,
};

export const settingsStore = writable<Settings>(initialState);

export const settings = {
    subscribe: settingsStore.subscribe,
    update: settingsStore.update,
    set: settingsStore.set,

    async load() {
        settingsStore.set(await commands.readSettings());
        setMode(get(settingsStore).theme);
    },

    async save() {
        await commands.saveSettings(get(settingsStore));
    },
};
