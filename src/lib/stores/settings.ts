import type { Settings } from '#/Settings';
import { exec } from '$lib/utils/exec';
import { setMode } from 'mode-watcher';
import { get, writable } from 'svelte/store';

const initialState: Settings = {
	first_run: true,
	language: 'en',
	theme: 'system',
	minimize_to_tray_on_close: false,
	context_menu: false,
	auto_startup: false,
	color: '',
	run_as_admin: false,
	install_config: {
		library_path: '',
		install_scope: 'current_user',
		all_users: {
			desktop_shortcut: false,
			registry_key: false,
			start_menu_shortcut: false,
			path_entries: false
		},
		current_user: {
			desktop_shortcut: false,
			registry_key: false,
			start_menu_shortcut: false,
			path_entries: false
		}
	}
};

export const settingsStore = writable<Settings>(initialState);

export const settings = {
	subscribe: settingsStore.subscribe,
	update: settingsStore.update,
	set: settingsStore.set,

	async load() {
		settingsStore.set(await exec<Settings>('LoadSettings'));
		setMode(get(settingsStore).theme);
	},

	async save() {
		await exec('SaveSettings', {
			settings: get(settingsStore)
		});
	}
};
