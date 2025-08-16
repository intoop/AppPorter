import { installConfig } from '$lib/stores/install_config';
import { exec } from '$lib/utils/exec';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { get } from 'svelte/store';

export interface ToolInstallProgress {
	mode: 'determinate' | 'indeterminate';
	value: number;
	status: string;
	isFinished: boolean;
	canClose: boolean;
	installPath?: string;
}

export interface ToolInstallResult {
	installPath: string;
}

export async function installTool(
	onProgress: (progress: ToolInstallProgress) => void
): Promise<ToolInstallResult> {
	const config = get(installConfig);

	let unlisten: UnlistenFn | null = null;

	try {
		onProgress({
			mode: 'indeterminate',
			value: 0,
			status: 'Preparing...',
			isFinished: false,
			canClose: false
		});

		unlisten = await listen('tool_install_progress', (event) => {
			const payload = event.payload as number;

			if (payload === 0) {
				onProgress({
					mode: 'indeterminate',
					value: 0,
					status: 'Preparing extraction...',
					isFinished: false,
					canClose: false
				});
			} else if (payload === 101) {
				onProgress({
					mode: 'determinate',
					value: 100,
					status: '',
					isFinished: true,
					canClose: true
				});
			} else if (payload > 0 && payload <= 100) {
				onProgress({
					mode: 'determinate',
					value: payload,
					status: `Extracting... ${payload}%`,
					isFinished: false,
					canClose: false
				});
			}
		});

		const result = await exec<string>('InstallTool', {
			config: {
				tool: {
					id: config.id,
					timestamp_add: config.timestamp_add,
					timestamp_update: config.timestamp_update,
					installed: false,
					url: config.url,
					archive_password: config.archive_password,
					details: config.tool_details,
					validation_status: {
						file_exists: false,
						path_exists: false
					},
					update_status: {
						update_available: false,
						last_final_url: '',
						last_etag: '',
						last_modify: '',
						last_check: ''
					}
				},
				archive_path_dir: config.tool_details.config.add_to_path?.[1],
				zip_path: config.zip_path
			}
		});

		return {
			installPath: result
		};
	} catch (error) {
		onProgress({
			mode: 'determinate',
			value: 0,
			status: 'Installation failed',
			isFinished: false,
			canClose: true
		});
		throw error;
	} finally {
		if (unlisten) {
			unlisten();
		}
	}
}
