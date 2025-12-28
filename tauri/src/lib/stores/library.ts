import { commands } from "$lib/bindings";
import type { Library } from "$lib/bindings";
import { writable } from "svelte/store";

const initialState: Library = [];

const libraryStore = writable<Library>(initialState);

export const library = {
    subscribe: libraryStore.subscribe,
    update: libraryStore.update,
    set: libraryStore.set,

    async load() {
        const result = await commands.loadLibrary();
        libraryStore.set(result);
    },
};
