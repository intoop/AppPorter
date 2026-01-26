import { type FileTreeNode } from "$lib/bindings";
import { writable } from "svelte/store";

export type installRoute =
    | "/install/home"
    | "/install/preview"
    | "/install/config";
export const installRoute = writable<installRoute>("/install/home");

export const isInstalling = writable<boolean>(false);

const fileTree = writable<FileTreeNode[]>([]);

export const installConfigService = {
    fileTree: fileTree,

    async reset() {
        installRoute.set("/install/home");
        fileTree.set([]);
    },
};
