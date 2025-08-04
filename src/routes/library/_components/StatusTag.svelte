<script lang="ts">
	import { Badge } from '$lib/components/ui/badge';
	import type { ItemTypes } from '$lib/stores/library';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		item: {
			type: ItemTypes;
			installed?: boolean;
			validation_status?: {
				file_exists?: boolean;
				registry_valid?: boolean;
				path_exists?: boolean;
			};
		};
		tagType: 'type' | 'status';
		onclick?: (item: Props['item']) => void;
	}

	const { item, tagType, onclick }: Props = $props();
	const dispatch = createEventDispatcher<{ click: typeof item }>();

	function getLibraryType(data: Props['item']) {
		if (data.type === 'app') {
			return {
				icon: 'Apps',
				variant: 'default' as const,
				value: 'App'
			};
		}

		if (data.type === 'url') {
			return {
				icon: 'Link',
				variant: 'secondary' as const,
				value: 'URL'
			};
		}

		if (data.type === 'tool') {
			return {
				icon: 'Wrench',
				variant: 'outline' as const,
				value: 'Tool'
			};
		}

		return {
			icon: 'HelpCircle',
			variant: 'outline' as const,
			value: 'App'
		};
	}

	function getLibraryStatus(data: Props['item']) {
		if (!data.installed) {
			return {
				icon: 'Download',
				variant: 'outline' as const,
				value: 'Not Installed'
			};
		}

		const validation = data.validation_status || {};

		if (data.type === 'app') {
			const isValid = validation.file_exists && validation.registry_valid && validation.path_exists;

			if (isValid) {
				return {
					icon: 'Check',
					variant: 'default' as const,
					value: 'Installed'
				};
			}

			return {
				icon: 'AlertTriangle',
				variant: 'destructive' as const,
				value: 'Validation Error'
			};
		}

		if (data.type === 'tool') {
			const isToolValid = validation.file_exists && validation.path_exists;

			if (isToolValid) {
				return {
					icon: 'Check',
					variant: 'default' as const,
					value: 'Installed'
				};
			}

			return {
				icon: 'AlertTriangle',
				variant: 'destructive' as const,
				value: 'Validation Error'
			};
		}

		return {
			icon: 'HelpCircle',
			variant: 'outline' as const,
			value: 'Not Installed'
		};
	}

	const typeInfo = $derived(getLibraryType(item));
	const statusInfo = $derived(getLibraryStatus(item));
</script>

{#if tagType === 'type'}
	<Badge variant={typeInfo.variant} class="cursor-pointer text-xs">
		{typeInfo.value}
	</Badge>
{:else}
	<Badge
		variant={statusInfo.variant}
		class="cursor-pointer text-xs"
		onclick={() => {
			if (onclick) onclick(item);
			dispatch('click', item);
		}}
	>
		{statusInfo.value}
	</Badge>
{/if}
