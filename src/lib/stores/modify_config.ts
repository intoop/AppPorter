import type { LibraryPackage } from '#/LibraryPackage';
import { writable } from 'svelte/store';

interface ModifyConfig {
	active: boolean;
	item: LibraryPackage;
}

const initialState: ModifyConfig = {
	active: false,
	item: {} as LibraryPackage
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
