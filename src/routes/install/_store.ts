import { writable } from 'svelte/store';

export type installRoute = '/install/home' | '/install/preview' | '/install/config';

export const installRoute = writable<installRoute>('/install/home');
