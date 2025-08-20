import type { InstallConfig } from '#/InstallConfig';
import type { Library } from '#/Library';
import type { LibraryPackage } from '#/LibraryPackage';
import type { Package } from '#/Package';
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
		return await exec<Package>('NewApp');
	},

	async newTool() {
		return await exec<Package>('NewTool');
	},

	async hasLink(url: string): Promise<boolean> {
		return await exec<boolean>('HasLink', { url });
	},

	async getPackage(id: string) {
		return await exec<LibraryPackage>('GetPackage', { id });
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

	async modify(new_package: LibraryPackage, id: string) {
		await exec('Modify', { new_package, id });
	}
};
