<script lang="ts">
	import type { Item } from '#/Item';
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import { AlertTriangle, AppWindow, Check, Download, Wrench } from '@lucide/svelte';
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
					variant: 'secondary' as const,
					class: 'bg-purple-500 text-white',
					value: 'Tool'
				};
		}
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

		switch (type) {
			case 'app':
				if (
					content.validation_status.file_exists &&
					content.validation_status.registry_valid &&
					content.validation_status.path_exists
				) {
					return {
						icon: Check,
						variant: 'default' as const,
						class: 'bg-green-500 text-white',
						value: 'Installed',
						isValidationError: false
					};
				} else {
					return {
						icon: AlertTriangle,
						variant: 'destructive' as const,
						class: 'bg-red-500 hover:bg-red-600 text-white',
						value: 'Validation Error',
						isValidationError: true
					};
				}
			case 'tool':
				if (content.validation_status.file_exists && content.validation_status.path_exists) {
					return {
						icon: Check,
						variant: 'secondary' as const,
						class: 'bg-teal-500 text-white',
						value: 'Installed',
						isValidationError: false
					};
				} else {
					return {
						icon: AlertTriangle,
						variant: 'destructive' as const,
						class: 'bg-pink-500 hover:bg-pink-600 text-white',
						value: 'Validation Error',
						isValidationError: true
					};
				}
		}
	}
</script>

{#if tagType === 'type'}
	<Badge
		variant={getLibraryType().variant}
		class="{getLibraryType().class} flex items-center gap-1 text-xs"
	>
		{@const IconComponent = getLibraryType().icon}
		<IconComponent class="size-3" />
		{getLibraryType().value}
	</Badge>
{:else if getLibraryStatus().isValidationError}
	<Button
		variant="destructive"
		class={getLibraryStatus().class}
		size="sm"
		onclick={() => {
			if (onclick) onclick(item);
			dispatch('click', item);
		}}
	>
		{@const IconComponent = getLibraryStatus().icon}
		<IconComponent class="size-4" />
		{getLibraryStatus().value}
	</Button>
{:else}
	<Badge
		variant={getLibraryStatus().variant}
		class="{getLibraryStatus().class} flex items-center gap-1 text-xs"
		onclick={() => {
			if (onclick) onclick(item);
			dispatch('click', item);
		}}
	>
		{@const IconComponent = getLibraryStatus().icon}
		<IconComponent class="size-3" />
		{getLibraryStatus().value}
	</Badge>
{/if}
