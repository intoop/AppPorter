import type { FileTreeNode } from '#/FileTreeNode';
import { writable } from 'svelte/store';

interface InstallConfig {
	config: InstallConfig;
	file_tree: FileTreeNode[];
}

const initialState: InstallConfig = {
	config: {} as InstallConfig,
	file_tree: []
};

export const installConfigStore = writable<InstallConfig>(initialState);

export const installConfig = {
	subscribe: installConfigStore.subscribe,
	update: installConfigStore.update,
	set: installConfigStore.set,

	async reset() {
		installConfigStore.set(initialState);
	}
};
