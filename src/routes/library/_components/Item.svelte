<script lang="ts">
	import type { Item } from '#/Item';
	import * as Card from '$lib/components/ui/card';
	import { AppWindow, Archive } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';
	import ContextMenu from './ContextMenu.svelte';
	import StatusTag from './StatusTag.svelte';
	import Validation from './Validation.svelte';

	interface Props {
		item: Item;
	}
	const { item }: Props = $props();
	const { type, content } = item;

	const dispatch = createEventDispatcher<{
		loadLibrary: void;
	}>();

	let validationOpen = $state(false);
	let contextMenuOpen = $state(false);

	function handleStatusClick() {
		switch (type) {
			case 'app':
				if (
					content.validation_status.file_exists &&
					content.validation_status.registry_valid &&
					content.validation_status.path_exists
				) {
					validationOpen = false;
				}
				break;
			case 'tool':
				if (content.validation_status.file_exists && content.validation_status.path_exists) {
					validationOpen = false;
				}
				break;
		}
	}

	function formatTimestamp() {
		const date = new Date(content.timestamp_add);
		return isNaN(date.getTime()) ? '' : date.toLocaleDateString();
	}

	function getIcon() {
		switch (type) {
			case 'app':
				return content.details.info.icon;
			case 'tool':
				return '';
		}
	}

	function getVersion() {
		switch (type) {
			case 'app':
				return content.details.info.version;
			case 'tool':
				return '';
		}
	}

	const isValidationError = $derived(() => {
		switch (type) {
			case 'app':
				if (
					content.validation_status.file_exists &&
					content.validation_status.registry_valid &&
					content.validation_status.path_exists
				) {
					return false;
				}
				break;
			case 'tool':
				if (content.validation_status.file_exists && content.validation_status.path_exists) {
					return false;
				}
				break;
		}

		return true;
	});
</script>

<Card.Root class="w-full py-3 {isValidationError() ? 'border-red-500 bg-red-50' : ''}">
	<Card.Content class="p-0">
		<div
			class="flex items-center p-2"
			role="button"
			tabindex="0"
			oncontextmenu={(e) => {
				e.preventDefault();
				contextMenuOpen = true;
			}}
		>
			<div class="mr-4 flex items-center justify-center">
				<div class="bg-muted flex size-10 items-center justify-center overflow-hidden rounded-lg">
					{#if getIcon()}
						<img src={getIcon()} class="size-8 object-contain" alt="App Icon" />
					{:else if type === 'tool'}
						<Archive class="size-6" />
					{:else}
						<AppWindow class="size-6" />
					{/if}
				</div>
			</div>

			<div class="min-w-0 flex-1">
				<div class="mb-2 flex flex-col">
					<span class="truncate text-sm font-medium">{content.details.info.name}</span>
					<div class="text-muted-foreground flex items-center gap-1 text-xs">
						<span>{getVersion() || 'Unknown Version'}</span>
					</div>
				</div>

				<div class="flex flex-col gap-1 text-xs">
					<span class="opacity-75">{formatTimestamp()}</span>
					{#if content.details.path.install_path}
						<span class="break-all opacity-75">{content.details.path.install_path}</span>
					{/if}
				</div>
			</div>

			<div class="mr-2 flex items-center gap-2">
				<StatusTag {item} tagType="type" />
				<StatusTag {item} tagType="status" onclick={() => handleStatusClick()} />
			</div>

			<ContextMenu
				{item}
				bind:open={contextMenuOpen}
				on:loadLibrary={() => dispatch('loadLibrary')}
			/>
		</div>
	</Card.Content>
</Card.Root>

<Validation {item} bind:open={validationOpen} on:loadLibrary={() => dispatch('loadLibrary')} />
