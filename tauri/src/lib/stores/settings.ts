import { commands, type Settings } from "$lib/bindings";
import { setMode } from "mode-watcher";
import { get, writable } from "svelte/store";

const initialState: Settings = {
    firstRun: true,
    language: "en",
    theme: "system",
    minimizeToTrayOnClose: false,
    contextMenu: false,
    autoStartup: false,
    color: "",
    runAsAdmin: false,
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
