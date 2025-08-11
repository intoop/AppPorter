<script lang="ts">
	import type { AppValidationStatus } from '#/AppValidationStatus';
	import type { Item } from '#/Item';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { AlertTriangle, AppWindow, Check, Download, HelpCircle, Wrench } from '@lucide/svelte';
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
				icon: AppWindow,
				variant: 'default' as const,
				class: 'bg-blue-500 text-white',
				value: 'App'
			};
		}

		if (type === 'tool') {
			return {
				icon: Wrench,
				variant: 'secondary' as const,
				class: 'bg-purple-500 text-white',
				value: 'Tool'
			};
		}

		return {
			icon: HelpCircle,
			variant: 'outline' as const,
			class: 'bg-gray-500 text-white',
			value: 'App'
		};
	}

	function getLibraryStatus() {
		if (!content.installed) {
			return {
				icon: Download,
				variant: 'outline' as const,
				class: 'bg-orange-500 text-white',
				value: 'Not Installed',
				isValidationError: false
			};
		}

		const validation = content.validation_status || {};

		if (type === 'app') {
			const appValidation = validation as AppValidationStatus;
			const isValid =
				appValidation.file_exists && appValidation.registry_valid && appValidation.path_exists;

			if (isValid) {
				return {
					icon: Check,
					variant: 'default' as const,
					class: 'bg-green-500 text-white',
					value: 'Installed',
					isValidationError: false
				};
			}

			return {
				icon: AlertTriangle,
				variant: 'destructive' as const,
				class: 'bg-red-500 hover:bg-red-600 text-white',
				value: 'Validation Error',
				isValidationError: true
			};
		}

		if (type === 'tool') {
			const isToolValid = validation.file_exists && validation.path_exists;

			if (isToolValid) {
				return {
					icon: Check,
					variant: 'secondary' as const,
					class: 'bg-teal-500 text-white',
					value: 'Installed',
					isValidationError: false
				};
			}

			return {
				icon: AlertTriangle,
				variant: 'destructive' as const,
				class: 'bg-pink-500 hover:bg-pink-600 text-white',
				value: 'Validation Error',
				isValidationError: true
			};
		}

		return {
			icon: HelpCircle,
			variant: 'outline' as const,
			class: 'bg-yellow-500 text-white',
			value: 'Not Installed',
			isValidationError: false
		};
	}

	const typeInfo = $derived(getLibraryType());
	const statusInfo = $derived(getLibraryStatus());
</script>

{#if tagType === 'type'}
	<Badge variant={typeInfo.variant} class="{typeInfo.class} flex items-center gap-1 text-xs">
		{@const IconComponent = typeInfo.icon}
		<IconComponent class="size-3" />
		{typeInfo.value}
	</Badge>
{:else if statusInfo.isValidationError}
	<Button
		variant="destructive"
		class={statusInfo.class}
		size="sm"
		onclick={() => {
			if (onclick) onclick(item);
			dispatch('click', item);
		}}
	>
		{@const IconComponent = statusInfo.icon}
		<IconComponent class="size-4" />
		{statusInfo.value}
	</Button>
{:else}
	<Badge
		variant={statusInfo.variant}
		class="{statusInfo.class} flex items-center gap-1 text-xs"
		onclick={() => {
			if (onclick) onclick(item);
			dispatch('click', item);
		}}
	>
		{@const IconComponent = statusInfo.icon}
		<IconComponent class="size-3" />
		{statusInfo.value}
	</Badge>
{/if}
