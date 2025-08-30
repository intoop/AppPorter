import { installConfig } from '$lib/stores/install_config';
import { exec } from '$lib/utils/exec';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { get } from 'svelte/store';

export interface InstallProgress {
	mode: 'determinate' | 'indeterminate';
	value: number;
	status: string;
	isFinished: boolean;
	canClose: boolean;
	installPath?: string;
	fullPath?: string;
}

export interface InstallResult {
	installPath: string;
	fullPath: string;
}

export async function install(
	onProgress: (progress: InstallProgress) => void
): Promise<InstallResult> {
	let unlisten: UnlistenFn | null = null;

	try {
		onProgress({
			mode: 'indeterminate',
			value: 0,
			status: 'Preparing...',
			isFinished: false,
			canClose: false
		});

		unlisten = await listen('install_progress', (event) => {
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

		const result = await exec<[string, string]>('Install', {
			config: get(installConfig)
		});

		return {
			installPath: result[0],
			fullPath: result[1]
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
