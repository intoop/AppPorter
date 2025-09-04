import type { FileTreeNode } from '#/FileTreeNode';
import type { InstallConfig } from '#/InstallConfig';
import { exec } from '$lib/utils/exec';
import { get, writable } from 'svelte/store';

export type installRoute = '/install/home' | '/install/preview' | '/install/config';
export const installRoute = writable<installRoute>('/install/home');

export const installConfig = writable<InstallConfig>({} as InstallConfig);

export const fileTree = writable<FileTreeNode[]>([]);

export const installConfigService = {
	config: installConfig,
	fileTree: fileTree,

	async reset() {
		installRoute.set('/install/home');
		installConfig.set(await exec<InstallConfig>('NewInstallConfig'));
		fileTree.set([]);
	},

	async refresh() {
		installConfig.set(
			await exec<InstallConfig>('RefreshInstallConfig', { config: get(installConfig) })
		);
	}
};
