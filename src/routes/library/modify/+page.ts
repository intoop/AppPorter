import { modifyConfig } from '$lib/stores/modify_config';
import { redirect } from '@sveltejs/kit';
import { get } from 'svelte/store';

export function load() {
	switch (get(modifyConfig).item.type) {
		case 'app':
			throw redirect(302, '/library/modify/app');
		case 'tool':
			throw redirect(302, '/library/modify/tool');
	}
}
