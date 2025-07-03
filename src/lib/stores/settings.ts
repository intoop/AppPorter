import type { Settings } from '#/Settings';
import { exec } from '$lib/utils/exec';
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
		current_user_only: false,
		all_users: {
			create_desktop_shortcut: false,
			create_registry_key: false,
			create_start_menu_shortcut: false,
			install_path: '',
			add_to_path: false
		},
		current_user: {
			create_desktop_shortcut: false,
			create_registry_key: false,
			create_start_menu_shortcut: false,
			install_path: '',
			add_to_path: false
		}
	},
	tool_install: {
		install_path: '',
		add_to_path: false
	}
};

export const settingsStore = writable<Settings>(initialState);

export const settings = {
	subscribe: settingsStore.subscribe,

	async loadSettings() {
		settingsStore.set(await exec<Settings>('LoadSettings'));
	},

	async saveSettings() {
		await exec('SaveSettings', {
			settings: get(settingsStore)
		});
	},

	update: settingsStore.update,
	set: settingsStore.set
};
