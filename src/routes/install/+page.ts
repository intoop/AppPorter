import { redirect } from '@sveltejs/kit';
import { get } from 'svelte/store';
import { installRoute } from './store';

export function load() {
	throw redirect(302, get(installRoute));
}
