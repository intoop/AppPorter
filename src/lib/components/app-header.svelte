<script lang="ts">
	import { Button } from '$lib/components/ui/button/index.js';
	import { Separator } from '$lib/components/ui/separator/index.js';
	import * as Sidebar from '$lib/components/ui/sidebar/index.js';
	import { settingsStore } from '$lib/stores/settings';
	import { window as tauriWindow } from '$lib/utils';
	import { exec } from '$lib/utils/exec';
	import Minus from '@lucide/svelte/icons/minus';
	import SidebarIcon from '@lucide/svelte/icons/sidebar';
	import X from '@lucide/svelte/icons/x';

	const sidebar = Sidebar.useSidebar();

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

<header
	class="bg-background sticky top-0 z-50 flex w-full items-center border-b"
	style="-webkit-app-region: drag"
>
	<div class="flex h-[var(--header-height)] w-full items-center gap-2 px-4">
		<Button class="size-8" variant="ghost" size="icon" onclick={sidebar.toggle}>
			<SidebarIcon />
		</Button>
		<Separator orientation="vertical" class="mr-2 h-4" />
		<div class="flex items-center gap-2">
			<img src="/appporter.svg" class="size-6" alt="AppPorter" />
			<span class="font-semibold">AppPorter</span>
		</div>
		<div class="ml-auto flex">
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
	</div>
</header>
