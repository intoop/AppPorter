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
	temp: {
		id: string;
		zip_path: string;
		timestamp_add: string;
		timestamp_update: string;
		url: string;
		archive_password: string;
		file_tree: FileTreeNode[];
	};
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
	temp: {
		id: '',
		zip_path: '',
		timestamp_add: '',
		timestamp_update: '',
		url: '',
		archive_password: '',
		file_tree: []
	},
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
			add_to_path: [false, '']
		},
		install_path: '',
		full_path: ''
	},
	tool_details: {
		name: '',
		add_to_path: [false, ''],
		install_path: ''
	}
};

export const installConfigStore = writable<InstallConfig>(initialState);

export const installConfig = {
	subscribe: installConfigStore.subscribe,

	setTempData(data: {
		id?: string;
		zip_path?: string;
		timestamp_add?: string;
		timestamp_update?: string;
		url?: string;
		archive_password?: string;
		file_tree?: FileTreeNode[];
	}) {
		installConfigStore.update((state) => ({
			...state,
			temp: {
				...state.temp,
				...(data.id !== undefined && { id: data.id }),
				...(data.zip_path !== undefined && { zip_path: data.zip_path }),
				...(data.timestamp_add !== undefined && { timestamp_add: data.timestamp_add }),
				...(data.timestamp_update !== undefined && { timestamp_update: data.timestamp_update }),
				...(data.url !== undefined && { url: data.url }),
				...(data.archive_password !== undefined && { archive_password: data.archive_password }),
				...(data.file_tree !== undefined && { file_tree: data.file_tree })
			}
		}));
	},

	clearTempData() {
		installConfigStore.update((state) => ({
			...state,
			temp: {
				id: '',
				zip_path: '',
				timestamp_add: '',
				timestamp_update: '',
				url: '',
				archive_password: '',
				file_tree: []
			}
		}));
	},

	confirmTempData() {
		installConfigStore.update((state) => ({
			...state,
			id: state.temp.id,
			zip_path: state.temp.zip_path,
			timestamp_add: state.temp.timestamp_add,
			timestamp_update: state.temp.timestamp_update,
			url: state.temp.url,
			archive_password: state.temp.archive_password,
			file_tree: state.temp.file_tree,
			temp: {
				id: '',
				zip_path: '',
				timestamp_add: '',
				timestamp_update: '',
				url: '',
				archive_password: '',
				file_tree: []
			}
		}));
	},

	update: installConfigStore.update,
	set: installConfigStore.set
};
