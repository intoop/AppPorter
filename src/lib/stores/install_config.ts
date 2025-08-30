import type { FileTreeNode } from '#/FileTreeNode';
import type { InstallConfig } from '#/InstallConfig';
import { exec } from '$lib/utils/exec';
import { writable, type Writable } from 'svelte/store';

const initialConfigState: InstallConfig = {} as InstallConfig;
export const installConfig: Writable<InstallConfig> = writable(initialConfigState);

const initialFileTreeState: FileTreeNode[] = [];
export const fileTree: Writable<FileTreeNode[]> = writable(initialFileTreeState);

export const installConfigService = {
	config: installConfig,
	fileTree: fileTree,

	async reset() {
		installConfig.set(await exec<InstallConfig>('NewInstallConfig'));
		fileTree.set(initialFileTreeState);
	}
};
