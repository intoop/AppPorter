import type { FileTreeNode } from '#/FileTreeNode';
import type { InstallConfig } from '#/InstallConfig';
import { exec } from '$lib/utils/exec';
import { writable } from 'svelte/store';

export type installRoute = '/install/home' | '/install/preview' | '/install/config';
export const installRoute = writable<installRoute>('/install/home');

const initialConfigState: InstallConfig = {} as InstallConfig;
export const installConfig = writable<InstallConfig>(initialConfigState);

const initialFileTreeState: FileTreeNode[] = [];
export const fileTree = writable<FileTreeNode[]>(initialFileTreeState);

export const installConfigService = {
	config: installConfig,
	fileTree: fileTree,

	async reset() {
		installConfig.set(await exec<InstallConfig>('NewInstallConfig'));
		fileTree.set(initialFileTreeState);
	}
};
