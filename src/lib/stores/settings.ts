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
	app_install: {
		default_library: 'C:\\PackPorter-Library',
		install_scope: 'currentuser',
		all_users: {
			create_desktop_shortcut: false,
			create_registry_key: false,
			create_start_menu_shortcut: false,
			add_to_path: false
		},
		current_user: {
			create_desktop_shortcut: false,
			create_registry_key: false,
			create_start_menu_shortcut: false,
			add_to_path: false
		}
	},
	tool_install: {
		default_library: 'C:\\PackPorter-Library',
		install_scope: 'currentuser',
		all_users: { add_to_path: false },
		current_user: { add_to_path: false }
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
