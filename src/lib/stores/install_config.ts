import type { FileTreeNode } from '#/FileTreeNode';
import type { InstallConfig } from '#/InstallConfig';
import { writable } from 'svelte/store';

interface InstallConfigStore {
	config: InstallConfig;
	file_tree: FileTreeNode[];
}

const initialState: InstallConfigStore = {
	config: {} as InstallConfig,
	file_tree: []
};

export const installConfigStore = writable<InstallConfigStore>(initialState);

export const installConfig = {
	subscribe: installConfigStore.subscribe,
	update: installConfigStore.update,
	set: installConfigStore.set,

	async reset() {
		installConfigStore.set(initialState);
	}
};
