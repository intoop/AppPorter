import type { App } from '#/App';
import type { InstallConfig } from '#/InstallConfig';
import type { Library } from '#/Library';
import type { LibraryApp } from '#/LibraryApp';
import { exec } from '$lib/utils/exec';
import { writable } from 'svelte/store';

const initialState: Library = [];

export const libraryStore = writable<Library>(initialState);

export const library = {
	subscribe: libraryStore.subscribe,
	update: libraryStore.update,
	set: libraryStore.set,

	async load() {
		const result = await exec<Library>('LoadLibrary');
		libraryStore.set(result);
	},

	async newApp() {
		return await exec<App>('NewApp');
	},

	async hasLink(url: string): Promise<boolean> {
		return await exec<boolean>('HasLink', { url });
	},

	async getApp(id: string) {
		return await exec<LibraryApp>('GetApp', { id });
	},

	async install(config: InstallConfig) {
		await exec('Install', config);
	},

	async uninstall(id: string) {
		await exec('Uninstall', { id });
	},

	async repair(id: string) {
		await exec('Repair', { id });
	},

	async reinstall(id: string) {
		await exec('Reinstall', { id });
	},

	async modify(new_app: LibraryApp, id: string) {
		await exec('Modify', { new_app, id });
	}
};
