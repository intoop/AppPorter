<script lang="ts">
	import { page } from '$app/stores';
	import AppHeader from '$lib/components/app-header.svelte';
	import AppSidebar from '$lib/components/app-sidebar.svelte';
	import { applyTheme } from '$lib/components/theme.js';
	import * as Sidebar from '$lib/components/ui/sidebar/index.js';
	import { Toaster } from '$lib/components/ui/sonner/index.js';
	import { env } from '$lib/stores/env';
	import { library } from '$lib/stores/library';
	import { settings } from '$lib/stores/settings';
	import { showError } from '$lib/utils/error';
	import { exec } from '$lib/utils/exec';
	import { listen } from '@tauri-apps/api/event';
	import { ModeWatcher } from 'mode-watcher';
	import { onMount } from 'svelte';
	import '../app.css';

	let { children } = $props();

	const getPageTitle = (pathname: string): string => {
		const routeTitleMap: Record<string, string> = {
			'/about': 'About',
			'/settings': 'Settings',
			'/library': 'Library',
			'/updates': 'Updates',
			'/install': 'Install',
			'/install/home': 'Install',
			'/install/preview': 'Preview',
			'/install/config/app': 'App Config',
			'/install/config/tool': 'Tool Config'
		};

		if (routeTitleMap[pathname]) {
			return routeTitleMap[pathname];
		}

		return 'AppPorter';
	};
	const currentTitle = $derived(getPageTitle($page.url.pathname));

	onMount(() => {
		document.addEventListener('keydown', function (event) {
			if (
				event.key === 'F5' ||
				(event.ctrlKey && event.key === 'r') ||
				(event.metaKey && event.key === 'r')
			) {
				event.preventDefault();
			}
		});

		globalThis.window.addEventListener('error', (event) => {
			console.error(event.error || event.message);
			showError(event.error || event.message);
		});

		globalThis.window.addEventListener('unhandledrejection', (event) => {
			console.error(event.reason);
			showError(event.reason);
		});

		env.load();
		settings.load();
		library.load();

		const applySystemTheme = async () => {
			const accentColor = await exec('GetAccentColor');
			if (accentColor && typeof accentColor === 'string' && accentColor.startsWith('#')) {
				applyTheme(accentColor);
			}
		};

		applySystemTheme();

		const observer = new MutationObserver((mutations) => {
			mutations.forEach((mutation) => {
				if (mutation.type === 'attributes' && mutation.attributeName === 'class') {
					applySystemTheme();
				}
			});
		});

		observer.observe(document.documentElement, {
			attributes: true,
			attributeFilter: ['class']
		});

		const unlistenThemeChange = listen('theme-color-changed', (event) => {
			const accentColor = event.payload as string;
			if (accentColor && accentColor.startsWith('#')) {
				applyTheme(accentColor);
			}
		});

		exec('GetAccentColor');

		return () => {
			observer.disconnect();
			unlistenThemeChange.then((unlisten) => unlisten());
		};
	});
</script>

<div class="h-screen overflow-hidden [--header-height:2.5rem]">
	<Sidebar.Provider class="flex h-full flex-col">
		<AppHeader />
		<div class="flex flex-1 overflow-hidden">
			<AppSidebar />
			<div class="bg-background flex size-full flex-col rounded-tl-lg border-t border-l">
				<div class="border-b p-4">
					<h1 class="text-xl font-semibold">{currentTitle}</h1>
				</div>
				<main class="flex-1 overflow-y-auto">
					{@render children?.()}
				</main>
			</div>
		</div>
	</Sidebar.Provider>
</div>

<svelte:window on:contextmenu|preventDefault />
<ModeWatcher />
<Toaster />
