<script lang="ts">
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import Install from '@lucide/svelte/icons/package-plus';
	import { setContext } from 'svelte';

	let { children } = $props();

	let Props = $state({
		handleInstallClick: () => {},
		isLoading: false
	});

	function setProps(props: { handleInstallClick: () => void; isLoading?: boolean }) {
		Props = { ...Props, ...props };
	}

	setContext('setProps', setProps);

	function handleBackClick() {
		goto('/install/preview');
	}
</script>

<div class="flex h-full flex-col">
	<div class="flex flex-1 flex-col gap-8 overflow-y-auto p-4">
		{@render children()}
	</div>

	<div class="flex items-center justify-between border-t p-4">
		<Button onclick={handleBackClick} variant="outline" class="flex items-center gap-2">
			<ArrowLeft class="size-4" />
			Back
		</Button>
		<Button
			onclick={Props.handleInstallClick}
			disabled={Props.isLoading}
			class="flex items-center gap-2"
		>
			<Install class="size-4" />
			Install
		</Button>
	</div>
</div>
