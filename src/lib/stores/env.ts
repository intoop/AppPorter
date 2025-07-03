import type { Env } from '#/Env';
import { exec } from '$lib/utils/exec';
import { writable } from 'svelte/store';

const initialState: Env = {
	debug: false,
	elevated: false,
	system_drive_letter: '',
	user_sid: '',
	username: ''
};

export const envStore = writable<Env>(initialState);

export const env = {
	subscribe: envStore.subscribe,

	async loadEnv() {
		envStore.set(await exec<Env>('LoadEnv'));
	},

	update: envStore.update,
	set: envStore.set
};
