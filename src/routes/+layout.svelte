<script lang="ts">
	import AppSidebar from '$lib/components/app-sidebar.svelte';
	import * as Sidebar from '$lib/components/ui/sidebar/index.js';
	import { settingsStore } from '$lib/stores/settings';
	import { window as tauriWindow } from '$lib/utils';
	import { exec } from '$lib/utils/exec';
	import Minus from '@lucide/svelte/icons/minus';
	import X from '@lucide/svelte/icons/x';
	import '../app.css';

	let { children } = $props();

	function handleMinimize() {
		tauriWindow.minimize();
	}

	function handleClose() {
		if ($settingsStore.minimize_to_tray_on_close) {
			tauriWindow.hide();
		} else {
			exec('Exit', {
				code: 0
			});
		}
	}
</script>

<div class="h-screen w-screen select-none">
	<div class="fixed top-0 right-0 z-50 flex h-auto bg-transparent">
		<button
			class="flex h-8 w-12 items-center justify-center hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
			onclick={handleMinimize}
		>
			<Minus class="size-4" />
		</button>
		<button
			class="group flex h-8 w-12 items-center justify-center hover:bg-[#c42b1c]"
			onclick={handleClose}
		>
			<X class="size-4 group-hover:text-white" />
		</button>
	</div>

	<div>
		<Sidebar.Provider>
			<AppSidebar />
			<main>
				<Sidebar.Trigger class="size-8" />
				{@render children?.()}
			</main>
		</Sidebar.Provider>
	</div>
</div>
