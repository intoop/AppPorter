import type { Item } from '#/Item';
import { writable } from 'svelte/store';

interface ModifyConfig {
	active: boolean;
	item: Item;
}

const initialState: ModifyConfig = {
	active: false,
	item: {} as Item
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
