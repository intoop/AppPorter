import type { Commands } from '#/Commands';
import { invoke } from '@tauri-apps/api/core';

export async function exec<T = unknown>(
	name: Commands['name'],
	params?: Record<string, unknown>
): Promise<T> {
	const result = await invoke<string>('exec', {
		cmd: {
			name: name,
			...params
		}
	});
	return JSON.parse(result);
}
