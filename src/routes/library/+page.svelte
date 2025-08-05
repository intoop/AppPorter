<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card';
	import { Input } from '$lib/components/ui/input';
	import * as Select from '$lib/components/ui/select';
	import { library } from '$lib/stores/library';
	import { exec } from '$lib/utils/exec';
	import { AppWindow, RefreshCw, Search } from '@lucide/svelte';
	import { onMount } from 'svelte';
	import ContextMenu from './_components/ContextMenu.svelte';
	import Item from './_components/Item.svelte';

	let loading = $state(false);
	let searchValue = $state('');
	let sortKey = $state('name');
	let sortOrder = $state(1);
	let selectedApp = $state<any>(null);
	let contextMenuRef: ContextMenu | null = $state(null);

	const sortOptions = [
		{ label: 'Name', value: 'name' },
		{ label: 'Publisher', value: 'publisher' },
		{ label: 'Date', value: 'date' }
	];

	const apps = $derived($library.apps);
	const tools = $derived($library.tools);

	function getItemName(type: 'app' | 'tool', item: any): string {
		if (type === 'app' && item.details?.info?.name) {
			return item.details.info.name;
		}
		if (type === 'tool' && item.details?.name) {
			return item.details.name;
		}
		return item.url;
	}

	function getSortValue(type: 'app' | 'tool', item: any, key: string): string {
		switch (key) {
			case 'name':
				return getItemName(type, item).toLowerCase();
			case 'publisher':
				return type === 'app' && item.details?.info?.publisher
					? item.details.info.publisher.toLowerCase()
					: '';
			default:
				return item.timestamp_add || '';
		}
	}

	const allItems = $derived(() => {
		const combined = [
			...apps.map((app) => ({ type: 'app' as const, content: app })),
			...tools.map((tool) => ({ type: 'tool' as const, content: tool }))
		];

		const searchLower = searchValue.toLowerCase();
		const filtered = searchValue
			? combined.filter((item) =>
					getItemName(item.type, item.content).toLowerCase().includes(searchLower)
				)
			: combined;

		return filtered.sort((a, b) => {
			const valueA = getSortValue(a.type, a.content, sortKey);
			const valueB = getSortValue(b.type, b.content, sortKey);
			return sortOrder * valueA.localeCompare(valueB);
		});
	});

	async function loadLibrary() {
		loading = true;
		await library.load();
		loading = false;
	}

	async function checkUpdates() {
		loading = true;
		await exec('CheckForUpdates');
		await library.load();
		loading = false;
	}

	function showContextMenu(event: CustomEvent<{ originalEvent: MouseEvent; item: any }>) {
		selectedApp = event.detail.item;
		if (contextMenuRef) {
			contextMenuRef.show();
		}
	}

	onMount(() => {
		loadLibrary();
	});
</script>

<div class="flex h-full flex-col overflow-auto p-4">
	<Card.Root class="mb-4 w-full shadow-sm">
		<Card.Header>
			<div class="flex w-full flex-wrap items-center justify-between gap-4">
				<div class="flex items-center gap-2">
					<AppWindow class="size-5" />
					<div class="min-w-32">
						<h2 class="text-lg font-medium">All Apps</h2>
						<p class="text-muted-foreground mt-0.5 text-xs">Manage your installed applications</p>
					</div>
				</div>

				<div class="flex flex-wrap items-center gap-4">
					<div class="flex items-center gap-2">
						<Button
							variant="outline"
							size="sm"
							class="h-8"
							disabled={loading}
							onclick={checkUpdates}
						>
							<RefreshCw class="mr-2 size-4" />
							Check Updates
						</Button>
						<Select.Root value={sortKey} type="single">
							<Select.Trigger class="w-40 text-sm"></Select.Trigger>
							<Select.Content>
								{#each sortOptions as option}
									<Select.Item value={option.value}>{option.label}</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
						<Button
							variant="outline"
							size="icon"
							class="size-8"
							onclick={() => (sortOrder = sortOrder * -1)}
						>
							↕️
						</Button>
					</div>

					<div class="relative">
						<Search class="text-muted-foreground absolute top-1/2 left-3 size-4 -translate-y-1/2" />
						<Input bind:value={searchValue} placeholder="Search" class="h-8 pl-9 text-sm" />
					</div>
				</div>
			</div>
		</Card.Header>

		<Card.Content>
			{#if loading}
				<div class="flex justify-center p-8">
					<div class="text-center">
						<RefreshCw class="text-muted-foreground mx-auto size-8 animate-spin" />
						<p class="text-muted-foreground mt-2 text-sm">Loading...</p>
					</div>
				</div>
			{:else if allItems.length === 0}
				<div class="flex flex-col items-center justify-center py-8">
					<AppWindow class="text-muted-foreground/30 size-16" />
					<p class="mt-2 text-center">No apps found</p>
					<p class="text-muted-foreground text-center text-sm">
						Install your first app to get started
					</p>
				</div>
			{:else}
				<div class="grid gap-4">
					{#each allItems() as item (item.content.id)}
						<Item {item} on:contextMenu={showContextMenu} on:loadLibrary={loadLibrary} />
					{/each}
				</div>
			{/if}
		</Card.Content>
	</Card.Root>

	<ContextMenu bind:this={contextMenuRef} item={selectedApp} on:loadLibrary={loadLibrary} />
</div>
