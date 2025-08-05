<script lang="ts">
	import type { Item } from '#/Item';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card';
	import { AppWindow, Archive, MoreVertical } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';
	import StatusTag from './StatusTag.svelte';
	import Validation from './Validation.svelte';

	interface Props {
		item: Item;
	}
	const { item }: Props = $props();
	const { type, content } = item;

	const dispatch = createEventDispatcher<{
		contextMenu: { originalEvent: MouseEvent; item: Item };
		loadLibrary: void;
	}>();

	let validationRef: Validation | null = $state(null);

	function formatTimestamp(timestamp: string) {
		if (!timestamp) return '';
		const date = new Date(timestamp);
		if (isNaN(date.getTime())) return '';
		return date.toLocaleDateString();
	}

	function handleStatusClick() {
		if (validationRef) {
			validationRef.handleStatusClick();
		}
	}

	function getName() {
		if (type === 'app' && content.details && 'info' in content.details && content.details.info) {
			return content.details.info.name || content.url;
		} else if (type === 'tool' && content.details && 'name' in content.details) {
			return content.details.name || content.url;
		}
		return content.url;
	}

	function getIcon() {
		if (type === 'app' && content.details && 'info' in content.details && content.details.info) {
			return content.details.info.icon;
		}
		return '';
	}

	function getVersion() {
		if (type === 'app' && content.details && 'info' in content.details && content.details.info) {
			return content.details.info.version;
		} else if (type === 'tool' && content.details && 'version' in content.details) {
			return content.details.version;
		}
		return '';
	}

	function getInstallPath() {
		if (content.details && 'install_path' in content.details) {
			return content.details.install_path;
		}
		return '';
	}

	function handleContextMenu(event: MouseEvent) {
		event.preventDefault();
		dispatch('contextMenu', { originalEvent: event, item });
	}
</script>

<Card.Root class="w-full">
	<Card.Content class="p-0">
		<div class="flex items-center p-4" oncontextmenu={handleContextMenu} role="button" tabindex="0">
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
					<span class="truncate text-sm font-medium">{getName()}</span>
					{#if type === 'app' || type === 'tool'}
						<div class="text-muted-foreground flex items-center gap-1 text-xs">
							<span>{getVersion() || 'Unknown Version'}</span>
						</div>
					{/if}
				</div>

				<div class="flex flex-col gap-1 text-xs">
					<span class="opacity-75">{formatTimestamp(content.timestamp_add || '')}</span>
					{#if getInstallPath()}
						<span class="break-all opacity-75">{getInstallPath()}</span>
					{/if}
				</div>
			</div>

			<div class="mr-2 flex items-center gap-2">
				<StatusTag {item} tagType="type" />
				<StatusTag {item} tagType="status" onclick={() => handleStatusClick()} />
			</div>

			<Button
				variant="outline"
				size="icon"
				class="size-8"
				onclick={(e) => dispatch('contextMenu', { originalEvent: e, item })}
			>
				<MoreVertical class="size-4" />
			</Button>
		</div>
	</Card.Content>
</Card.Root>

<Validation bind:this={validationRef} {item} on:loadLibrary={() => dispatch('loadLibrary')} />
