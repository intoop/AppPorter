<script lang="ts">
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import { modifyConfig } from '$lib/stores/modify_config';
	import { ArrowLeft } from '@lucide/svelte';
	import Save from '@lucide/svelte/icons/save';
	import { setContext } from 'svelte';

	let { children } = $props();

	let Props = $state({
		handleModifyClick: () => {},
		isLoading: false
	});

	function setProps(props: { handleModifyClick: () => void; isLoading?: boolean }) {
		Props = { ...Props, ...props };
	}

	setContext('setProps', setProps);

	function handleBackClick() {
		goto('/library');
		$modifyConfig.active = false;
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
			onclick={Props.handleModifyClick}
			disabled={Props.isLoading}
			class="flex items-center gap-2"
		>
			<Save class="size-4" />
			Modify
		</Button>
	</div>
</div>
