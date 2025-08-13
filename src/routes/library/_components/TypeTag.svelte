<script lang="ts">
	import type { Item } from '#/Item';
	import { Badge } from '$lib/components/ui/badge';
	import { AppWindow, Wrench } from '@lucide/svelte';

	interface Props {
		item: Item;
	}

	const { item }: Props = $props();
	const { type } = item;

	function getLibraryType() {
		switch (type) {
			case 'app':
				return {
					icon: AppWindow,
					variant: 'default' as const,
					class: 'bg-blue-500 text-white',
					value: 'App'
				};
			case 'tool':
				return {
					icon: Wrench,
					variant: 'default' as const,
					class: 'bg-purple-500 text-white',
					value: 'Tool'
				};
		}
	}
</script>

<Badge
	variant={getLibraryType().variant}
	class="{getLibraryType().class} flex items-center gap-1 text-xs"
>
	{@const IconComponent = getLibraryType().icon}
	<IconComponent class="size-3" />
	{getLibraryType().value}
</Badge>
