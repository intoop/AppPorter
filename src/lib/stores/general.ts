import type { Settings } from '#/Settings';
import { writable } from 'svelte/store';

type Pages =
	| 'Home'
	| 'Install_App_Config'
	| 'Install_App_Progress'
	| 'Install_Tool_Config'
	| 'Install_Tool_Progress';

interface Drawer {
	directory_selector: [boolean, string];
	preview: boolean;
	reinstall: [boolean, string];
	uninstall: [boolean, string];
	app_modify: [boolean, string];
	tool_modify: [boolean, string];
}

interface General {
	page: Pages;
	drawer: Drawer;
	initialSettings: Settings | null;
	isBasicSettingsChanged: boolean;
	isDarkMode: boolean;
}

const initialState: General = {
	page: 'Home',
	drawer: {
		preview: false,
		uninstall: [false, ''],
		directory_selector: [false, ''],
		reinstall: [false, ''],
		app_modify: [false, ''],
		tool_modify: [false, '']
	},
	initialSettings: null,
	isBasicSettingsChanged: false,
	isDarkMode:
		typeof window !== 'undefined'
			? window.matchMedia('(prefers-color-scheme: dark)').matches
			: false
};

export const generalStore = writable<General>(initialState);

export const general = {
	subscribe: generalStore.subscribe,

	async setInitialSettings() {
		const { settings } = await import('./settings');
		let currentSettings: Settings;
		settings.subscribe((value) => {
			currentSettings = value;
		})();

		generalStore.update((state) => ({
			...state,
			initialSettings: currentSettings
		}));
	},

	update: generalStore.update,
	set: generalStore.set
};
