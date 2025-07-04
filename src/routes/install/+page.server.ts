import { redirect } from '@sveltejs/kit';
import type { PageServerLoad } from '../$types';

export const load: PageServerLoad = ({ cookies }) => {
	const recent = cookies.get('recent_install_page');
	if (recent) {
		throw redirect(302, recent);
	}
	throw redirect(302, '/install/home');
};
