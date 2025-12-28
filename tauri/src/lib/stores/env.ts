import { commands, type Env } from "$lib/bindings";
import { writable } from "svelte/store";

const initialState: Env = {
    debug: false,
    elevated: false,
    system_drive_letter: "",
    user_sid: "",
    username: "",
};

const envStore = writable<Env>(initialState);

export const env = {
    subscribe: envStore.subscribe,
    update: envStore.update,
    set: envStore.set,

    async load() {
        envStore.set(await commands.readEnv());
    },
};
