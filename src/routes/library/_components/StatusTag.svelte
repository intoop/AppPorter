<script lang="ts">
	import type { AppValidationStatus } from '#/AppValidationStatus';
	import type { Item } from '#/Item';
	import { Badge } from '$lib/components/ui/badge';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		item: Item;
		tagType: 'type' | 'status';
		onclick?: (item: Props['item']) => void;
	}

	const { item, tagType, onclick }: Props = $props();
	const { type, content } = item;

	const dispatch = createEventDispatcher<{ click: typeof item }>();

	function getLibraryType() {
		if (type === 'app') {
			return {
				icon: 'Apps',
				variant: 'default' as const,
				value: 'App'
			};
		}

		if (type === 'tool') {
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

	function getLibraryStatus() {
		if (!content.installed) {
			return {
				icon: 'Download',
				variant: 'outline' as const,
				value: 'Not Installed'
			};
		}

		const validation = content.validation_status || {};

		if (type === 'app') {
			const appValidation = validation as AppValidationStatus;
			const isValid =
				appValidation.file_exists && appValidation.registry_valid && appValidation.path_exists;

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

		if (type === 'tool') {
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

	const typeInfo = $derived(getLibraryType());
	const statusInfo = $derived(getLibraryStatus());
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
