<script lang="ts">
	import SiteHeader from '$lib/components/app-header.svelte';
	import AppSidebar from '$lib/components/app-sidebar.svelte';
	import * as Sidebar from '$lib/components/ui/sidebar/index.js';
	import '../app.css';

	let { children } = $props();
</script>

<div class="h-screen overflow-hidden [--header-height:2.5rem]">
	<Sidebar.Provider class="flex h-full flex-col">
		<SiteHeader />
		<div class="flex flex-1 overflow-hidden">
			<AppSidebar />
			<Sidebar.Inset class="flex-1 overflow-hidden">
				<main class="h-full overflow-y-auto">
					{@render children?.()}
				</main>
			</Sidebar.Inset>
		</div>
	</Sidebar.Provider>
</div>
