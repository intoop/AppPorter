<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card';
	import type { ItemTypes } from '$lib/stores/library';
	import { AppWindow, Archive, Link, MoreVertical } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';
	import StatusTag from './StatusTag.svelte';
	import Validation from './Validation.svelte';

	interface Props {
		item: {
			id: string;
			timestamp_add?: string;
			timestamp_update?: string;
			url: string;
			type: ItemTypes;
			installed?: boolean;
			details?: {
				info?: {
					name: string;
					icon: string;
					publisher: string;
					version: string;
				};
				name?: string;
				version?: string;
				install_path?: string;
			};
			validation_status?: {
				file_exists?: boolean;
				registry_valid?: boolean;
				path_exists?: boolean;
			};
		};
	}

	const { item }: Props = $props();
	const dispatch = createEventDispatcher<{
		contextMenu: { originalEvent: MouseEvent; data: Props['item'] };
		loadLibrary: void;
	}>();

	let validationRef: Validation | null = $state(null);

	function formatTimestamp(timestamp: string) {
		if (!timestamp) return '';
		const date = new Date(timestamp);
		if (isNaN(date.getTime())) return '';
		return date.toLocaleDateString();
	}

	function handleStatusClick(app: Props['item']) {
		if (validationRef) {
			validationRef.handleStatusClick(app);
		}
	}

	function getName(item: Props['item']) {
		if (item.type === 'app' && item.details && 'info' in item.details && item.details.info) {
			return item.details.info.name || item.url;
		} else if (item.type === 'tool' && item.details && 'name' in item.details) {
			return item.details.name || item.url;
		} else if (item.type === 'url') {
			return item.url;
		}
		return item.url;
	}

	function getIcon(item: Props['item']) {
		if (item.type === 'app' && item.details && 'info' in item.details && item.details.info) {
			return item.details.info.icon;
		}
		return '';
	}

	function getVersion(item: Props['item']) {
		if (item.type === 'app' && item.details && 'info' in item.details && item.details.info) {
			return item.details.info.version;
		} else if (item.type === 'tool' && item.details && 'version' in item.details) {
			return item.details.version;
		}
		return '';
	}

	function getInstallPath(item: Props['item']) {
		if (item.details && 'install_path' in item.details) {
			return item.details.install_path;
		}
		return '';
	}

	function handleContextMenu(event: MouseEvent) {
		event.preventDefault();
		dispatch('contextMenu', { originalEvent: event, data: item });
	}
</script>

<Card.Root class="w-full">
	<Card.Content class="p-0">
		<div class="flex items-center p-4" oncontextmenu={handleContextMenu} role="button" tabindex="0">
			<div class="mr-4 flex items-center justify-center">
				<div class="bg-muted flex size-10 items-center justify-center overflow-hidden rounded-lg">
					{#if getIcon(item)}
						<img src={getIcon(item)} class="size-8 object-contain" alt="App Icon" />
					{:else if item.type === 'url'}
						<Link class="size-6" />
					{:else if item.type === 'tool'}
						<Archive class="size-6" />
					{:else}
						<AppWindow class="size-6" />
					{/if}
				</div>
			</div>

			<div class="min-w-0 flex-1">
				<div class="mb-2 flex flex-col">
					<span class="truncate text-sm font-medium">{getName(item)}</span>
					{#if item.type === 'app' || item.type === 'tool'}
						<div class="text-muted-foreground flex items-center gap-1 text-xs">
							<span>{getVersion(item) || 'Unknown Version'}</span>
						</div>
					{/if}
				</div>

				<div class="flex flex-col gap-1 text-xs">
					<span class="opacity-75">{formatTimestamp(item.timestamp_add || '')}</span>
					{#if getInstallPath(item)}
						<span class="break-all opacity-75">{getInstallPath(item)}</span>
					{/if}
				</div>
			</div>

			<div class="mr-2 flex items-center gap-2">
				<StatusTag {item} tagType="type" />
				<StatusTag {item} tagType="status" onclick={() => handleStatusClick(item)} />
			</div>

			<Button
				variant="outline"
				size="icon"
				class="size-8"
				onclick={(e) => dispatch('contextMenu', { originalEvent: e, data: item })}
			>
				<MoreVertical class="size-4" />
			</Button>
		</div>
	</Card.Content>
</Card.Root>

<Validation bind:this={validationRef} {item} on:loadLibrary={() => dispatch('loadLibrary')} />
