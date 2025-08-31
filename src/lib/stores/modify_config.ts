import type { LibraryApp } from '#/LibraryApp';
import { writable } from 'svelte/store';

interface ModifyConfig {
	active: boolean;
	item: LibraryApp;
}

const initialState: ModifyConfig = {
	active: false,
	item: {} as LibraryApp
};

export const modifyConfigStore = writable<ModifyConfig>(initialState);

export const modifyConfig = {
	subscribe: modifyConfigStore.subscribe,
	update: modifyConfigStore.update,
	set: modifyConfigStore.set,

	async reset() {
		modifyConfigStore.set(initialState);
	}
};
