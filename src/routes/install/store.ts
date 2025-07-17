import { writable } from 'svelte/store';

export type installRoute =
	| '/install/home'
	| '/install/preview'
	| '/install/config/app'
	| '/install/config/tool';

export const installRoute = writable<installRoute>('/install/home');
