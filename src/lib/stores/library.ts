import type { App } from '#/App';
import type { Item } from '#/Item';
import type { Library } from '#/Library';
import type { Tool } from '#/Tool';
import { exec } from '$lib/utils/exec';
import { derived, get, writable } from 'svelte/store';

const initialState: Library = {
	apps: [],
	tools: []
};

export const libraryStore = writable<Library>(initialState);

export const library = {
	subscribe: libraryStore.subscribe,
	update: libraryStore.update,
	set: libraryStore.set,

	installedApps: derived(libraryStore, ($library) => $library.apps.filter((app) => app.installed)),

	installedTools: derived(libraryStore, ($library) =>
		$library.tools.filter((tool) => tool.installed)
	),

	async load() {
		const result = await exec<Library>('LoadLibrary');
		libraryStore.set(result);
	},

	async save() {
		await exec('SaveLibrary', {
			library: get(libraryStore)
		});
	},

	async hasLink(url: string): Promise<boolean> {
		return await exec<boolean>('HasLink', { url });
	},

	async getApp(id: string) {
		return await exec<App>('GetApp', { id });
	},

	async getTool(id: string) {
		return await exec<Tool>('GetTool', { id });
	},

	async getById(id: string) {
		const state = get(libraryStore);
		const app = state.apps.find((a) => a.id === id);
		if (app) return app;
		const tool = state.tools.find((t) => t.id === id);
		if (tool) return tool;
		return null;
	},

	async executeUninstall(item: Item) {
		switch (item.type) {
			case 'app':
				await exec('UninstallApp', { id: item.content.id });
				break;
			case 'tool':
				await exec('UninstallTool', { id: item.content.id });
				break;
		}

		await this.load();
	},

	async remove(id: string) {
		await exec('Remove', { id });
		await this.load();
	}
};
