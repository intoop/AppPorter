export const prerender = true;
export const ssr = false;

//import { redirect } from "@sveltejs/kit";
//
//let isInitialLoad = true;
//
///** @type {import('./$types').LayoutLoad} */
//export function load({ url }) {
//    if (isInitialLoad) {
//        isInitialLoad = false;
//        if (url.pathname !== "/") {
//            throw redirect(302, "/");
//        }
//    }
//}
