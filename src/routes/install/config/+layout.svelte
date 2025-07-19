<script lang="ts">
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import { setContext } from 'svelte';

	let { children } = $props();

	interface LayoutProps {
		backPath?: string;
		actionButton?: {
			text: string;
			icon: any;
			onclick: () => void;
		};
	}

	let layoutProps = $state<LayoutProps>({
		backPath: '/'
	});

	function handleBackClick() {
		goto(layoutProps.backPath || '/');
	}

	function setLayoutProps(props: LayoutProps) {
		layoutProps = { ...layoutProps, ...props };
	}

	setContext('setLayoutProps', setLayoutProps);
</script>

<div class="mx-auto flex max-w-5xl flex-col gap-8 p-4">
	{@render children()}

	<div class="flex items-center justify-between py-4">
		<Button onclick={handleBackClick} variant="outline" class="flex items-center gap-2">
			<ArrowLeft class="size-4" />
			Back
		</Button>
		{#if layoutProps.actionButton}
			<Button onclick={layoutProps.actionButton.onclick} class="flex items-center gap-2">
				<layoutProps.actionButton.icon class="size-4" />
				{layoutProps.actionButton.text}
			</Button>
		{/if}
	</div>
</div>
