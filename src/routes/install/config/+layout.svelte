<script lang="ts">
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import Install from '@lucide/svelte/icons/package-plus';
	import { setContext } from 'svelte';

	let { children } = $props();

	let Props = $state({
		handleInstallClick: () => {}
	});

	function setProps(props: { handleInstallClick: () => void }) {
		Props = { ...props };
	}

	setContext('setProps', setProps);

	function handleBackClick() {
		goto('/install/preview');
	}
</script>

<div class="mx-auto flex max-w-5xl flex-col gap-8 p-4">
	{@render children()}

	<div class="flex items-center justify-between py-4">
		<Button onclick={handleBackClick} variant="outline" class="flex items-center gap-2">
			<ArrowLeft class="size-4" />
			Back
		</Button>
		<Button onclick={Props.handleInstallClick} class="flex items-center gap-2">
			<Install class="size-4" />
			Install
		</Button>
	</div>
</div>
