import type { AppDetails } from '#/AppDetails';
import type { FileTreeNode } from '#/FileTreeNode';
import type { ToolDetails } from '#/ToolDetails';
import { writable } from 'svelte/store';

interface InstallConfig {
	id: string;
	zip_path: string;
	timestamp_add: string;
	timestamp_update: string;
	url: string;
	archive_password: string;
	file_tree: FileTreeNode[];

	archive_exe_path?: string;
	archive_path_dir?: string;
	app_details: AppDetails;
	tool_details: ToolDetails;
}

const initialState: InstallConfig = {
	id: '',
	zip_path: '',
	timestamp_add: '',
	timestamp_update: '',
	url: '',
	archive_password: '',
	file_tree: [],

	app_details: {
		current_user_only: false,
		info: {
			name: '',
			icon: '',
			publisher: '',
			version: ''
		},
		config: {
			custom_icon: false,
			create_desktop_shortcut: false,
			create_start_menu_shortcut: true,
			create_registry_key: false,
			add_to_path: null
		},
		path: {
			install_path: '',
			full_path: ''
		}
	},
	tool_details: {
		info: {
			name: ''
		},
		config: {
			add_to_path: null
		},
		path: {
			install_path: ''
		}
	}
};

export const installConfigStore = writable<InstallConfig>(initialState);

export const installConfig = {
	subscribe: installConfigStore.subscribe,
	update: installConfigStore.update,
	set: installConfigStore.set,

	async reset() {
		installConfigStore.set(initialState);
	}
};
