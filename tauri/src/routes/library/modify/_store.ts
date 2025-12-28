import type { LibraryApp } from "$lib/bindings";
import { writable } from "svelte/store";

const initialConfigState: LibraryApp = {} as LibraryApp;
export const modifyConfig = writable<LibraryApp>(initialConfigState);

const initialActiveState: boolean = false;
export const activeState = writable<boolean>(initialActiveState);

export const modifyConfigService = {
    config: modifyConfig,
    activeState: activeState,

    async reset() {
        modifyConfig.set(initialConfigState);
        activeState.set(initialActiveState);
    },
};
