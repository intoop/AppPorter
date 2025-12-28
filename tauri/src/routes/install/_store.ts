import { commands, type FileTreeNode, type InstallConfig } from "$lib/bindings";
import { writable } from "svelte/store";

export type installRoute =
    | "/install/home"
    | "/install/preview"
    | "/install/config";
export const installRoute = writable<installRoute>("/install/home");

export const installConfig = writable<InstallConfig>({} as InstallConfig);

export const isInstalling = writable<boolean>(false);

const fileTree = writable<FileTreeNode[]>([]);

export const installConfigService = {
    config: installConfig,
    fileTree: fileTree,

    async reset() {
        installRoute.set("/install/home");
        installConfig.set(await commands.newInstallConfig());
        fileTree.set([]);
    },
};
