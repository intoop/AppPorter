<script lang="ts">
	import { Button } from '$lib/components/ui/button/index.js';
	import { Separator } from '$lib/components/ui/separator/index.js';
	import * as Sidebar from '$lib/components/ui/sidebar/index.js';
	import { settingsStore } from '$lib/stores/settings';
	import { window as tauriWindow } from '$lib/utils';
	import { exec } from '$lib/utils/exec';
	import SidebarIcon from '@lucide/svelte/icons/sidebar';
	import { onMount } from 'svelte';
	import { writable } from 'svelte/store';

	const sidebar = Sidebar.useSidebar();
	const isMaximized = writable(false);

	onMount(() => {
		tauriWindow.isMaximized().then((v: boolean) => isMaximized.set(v));
		tauriWindow.onResized(() => {
			tauriWindow.isMaximized().then((v: boolean) => isMaximized.set(v));
		});
	});

	function handleMinimize() {
		tauriWindow.minimize();
	}

	function handleMaximize() {
		isMaximized.update((v) => {
			if (v) {
				tauriWindow.unmaximize();
				return false;
			} else {
				tauriWindow.maximize();
				return true;
			}
		});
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
		<Button
			class="size-8 rounded-[6px] transition-colors duration-100"
			variant="ghost"
			size="icon"
			onclick={sidebar.toggle}
		>
			<SidebarIcon />
		</Button>
		<Separator orientation="vertical" class="mr-2 h-4" />
		<div class="flex items-center gap-2">
			<img src="/appporter.svg" class="size-6" alt="AppPorter" />
			<span class="font-semibold">AppPorter</span>
		</div>
		<div class="fixed top-0 right-0 flex h-auto">
			<Button
				class="flex h-7 w-11 items-center justify-center rounded-none hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
				variant="ghost"
				size="icon"
				onclick={handleMinimize}
			>
				<span class="windows-native-icon flex items-center justify-center text-base leading-none"
					>&#xe921;</span
				>
			</Button>
			<Button
				class="flex h-7 w-11 items-center justify-center rounded-none hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
				variant="ghost"
				size="icon"
				onclick={handleMaximize}
			>
				{#if $isMaximized}
					<span class="windows-native-icon flex items-center justify-center text-base leading-none"
						>&#xe923;</span
					>
				{:else}
					<span class="windows-native-icon flex items-center justify-center text-base leading-none"
						>&#xe922;</span
					>
				{/if}
			</Button>
			<Button
				class="group flex h-7 w-11 items-center justify-center rounded-none hover:bg-[#c42b1c]"
				variant="ghost"
				size="icon"
				onclick={handleClose}
			>
				<span
					class="windows-native-icon flex items-center justify-center text-base leading-none group-hover:text-white"
					>&#xe8bb;</span
				>
			</Button>
		</div>
	</div>
</header>
