import { commands, type App } from '$lib/bindings';
import type { InstallConfig } from '$lib/bindings';
import type { Library } from '$lib/bindings';
import type { LibraryApp } from '$lib/bindings';
import { writable } from 'svelte/store';

const initialState: Library = [];

export const libraryStore = writable<Library>(initialState);

export const library = {
	subscribe: libraryStore.subscribe,
	update: libraryStore.update,
	set: libraryStore.set,

	async load() {
		const result = await commands.loadLibrary();
		libraryStore.set(result);
	},

	async newApp() {
		return await commands.newApp();
	},

	async hasLink(url: string): Promise<boolean> {
		return await commands.hasLink(url);
	},

	async install(config: InstallConfig) {
		await commands.install(config);
	},

	async uninstall(id: string) {
		await commands.uninstall(id);
	},

	async repair(id: string) {
		await commands.repair(id);
	},

	async reinstall(id: string, archivePath: string) {
		await commands.reinstall(id, archivePath);
	},

	async modify(new_app: LibraryApp, id: string) {
		await commands.modify(new_app, id);
	}
};
