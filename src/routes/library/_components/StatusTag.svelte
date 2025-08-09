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
				class: 'bg-blue-500 hover:bg-blue-600 text-white',
				value: 'App'
			};
		}

		if (type === 'tool') {
			return {
				icon: 'Wrench',
				variant: 'secondary' as const,
				class: 'bg-purple-500 hover:bg-purple-600 text-white',
				value: 'Tool'
			};
		}

		return {
			icon: 'HelpCircle',
			variant: 'outline' as const,
			class: 'bg-gray-500 hover:bg-gray-600 text-white',
			value: 'App'
		};
	}

	function getLibraryStatus() {
		if (!content.installed) {
			return {
				icon: 'Download',
				variant: 'outline' as const,
				class: 'bg-orange-500 hover:bg-orange-600 text-white',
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
					class: 'bg-green-500 hover:bg-green-600 text-white',
					value: 'Installed'
				};
			}

			return {
				icon: 'AlertTriangle',
				variant: 'destructive' as const,
				class: 'bg-red-500 hover:bg-red-600 text-white',
				value: 'Validation Error'
			};
		}

		if (type === 'tool') {
			const isToolValid = validation.file_exists && validation.path_exists;

			if (isToolValid) {
				return {
					icon: 'Check',
					variant: 'secondary' as const,
					class: 'bg-teal-500 hover:bg-teal-600 text-white',
					value: 'Installed'
				};
			}

			return {
				icon: 'AlertTriangle',
				variant: 'destructive' as const,
				class: 'bg-pink-500 hover:bg-pink-600 text-white',
				value: 'Validation Error'
			};
		}

		return {
			icon: 'HelpCircle',
			variant: 'outline' as const,
			class: 'bg-yellow-500 hover:bg-yellow-600 text-white',
			value: 'Not Installed'
		};
	}

	const typeInfo = $derived(getLibraryType());
	const statusInfo = $derived(getLibraryStatus());
</script>

{#if tagType === 'type'}
	<Badge variant={typeInfo.variant} class="{typeInfo.class} cursor-pointer text-xs">
		{typeInfo.value}
	</Badge>
{:else}
	<Badge
		variant={statusInfo.variant}
		class="{statusInfo.class} cursor-pointer text-xs"
		onclick={() => {
			if (onclick) onclick(item);
			dispatch('click', item);
		}}
	>
		{statusInfo.value}
	</Badge>
{/if}
