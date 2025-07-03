<script lang="ts">
	import AppSidebar from '$lib/components/app-sidebar.svelte';
	import * as Sidebar from '$lib/components/ui/sidebar/index.js';
	import Minus from '@lucide/svelte/icons/minus';
	import X from '@lucide/svelte/icons/x';
	import '../app.css';

	let { children } = $props();

	function handleMinimize() {
		// TODO: Implement window minimize
	}

	function handleClose() {
		// TODO: Implement window close with tray support
	}
</script>

<div class="h-screen w-screen select-none">
	<div class="fixed top-0 right-0 z-50 flex h-auto">
		<button
			class="flex h-8 w-12 items-center justify-center hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
			onclick={handleMinimize}
		>
			<Minus />
		</button>
		<button
			class="group flex h-8 w-12 items-center justify-center hover:bg-[#c42b1c]"
			onclick={handleClose}
		>
			<X />
		</button>
	</div>

	<div>
		<Sidebar.Provider>
			<AppSidebar />
			<main>
				<Sidebar.Trigger />
				{@render children?.()}
			</main>
		</Sidebar.Provider>
	</div>
</div>
