<script lang="ts">
	import type { Item } from '#/Item';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import { library } from '$lib/stores/library';
	import { exec } from '$lib/utils/exec';
	import {
		AppWindow,
		Archive,
		Download,
		Edit,
		Folder,
		MoreVertical,
		Play,
		Settings,
		Trash2
	} from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';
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

	let validationRef: Validation | null = $state(null);
	let contextMenuOpen = $state(false);

	const menuItems = $derived(() => {
		const items = [
			{
				label: 'Install',
				icon: Download,
				command: () => previewUrl(),
				visible: !content.installed
			},
			{
				label: 'Open',
				icon: Play,
				command: () => openApp(),
				visible: content.installed && type === 'app'
			},
			{
				label: 'Open Install Folder',
				icon: Folder,
				command: () => openInstallFolder(),
				visible: content.installed
			},
			{
				label: 'Open Registry',
				icon: Settings,
				command: () => openRegistry(),
				visible:
					content.installed &&
					type === 'app' &&
					'config' in content.details &&
					content.details.config?.create_registry_key
			},
			{
				label: 'Modify',
				icon: Edit,
				command: () => handleModify(),
				visible: content.installed && (type === 'app' || type === 'tool')
			},
			{
				label: type === 'tool' ? 'Delete' : content.installed ? 'Uninstall' : 'Remove',
				icon: Trash2,
				command: () => handleUninstall(),
				visible: true
			}
		];
		return items;
	});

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

	function handleModify() {
		// TODO: Handle modify through store
	}

	async function previewUrl() {
		await exec('PreviewUrl', {
			url: content.url
		});
	}

	async function openApp() {
		if (type === 'app' && 'path' in content.details) {
			await exec('OpenApp', {
				path: content.details.path.full_path
			});
		}
	}

	async function openInstallFolder() {
		await exec('OpenFolder', {
			path: content.details.path.install_path
		});
	}

	async function openRegistry() {
		if (type === 'app' && content.details.info) {
			await exec('OpenRegistry', {
				app_name: content.details.info.name,
				current_user_only: content.details.current_user_only
			});
		}
	}

	async function handleUninstall() {
		if (content.installed) {
			await library.executeUninstall(item);
		} else {
			await library.remove(content.id);
		}
		dispatch('loadLibrary');
		contextMenuOpen = false;
	}

	function getName() {
		if (type === 'app' && content.details && 'info' in content.details && content.details.info) {
			return content.details.info.name || content.url;
		} else if (type === 'tool' && content.details && 'info' in content.details) {
			return content.details.info.name || content.url;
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
		}
		return '';
	}

	function getInstallPath() {
		if (content.details && 'path' in content.details) {
			return content.details.path.install_path;
		}
		return '';
	}

	const isValidationError = $derived(() => {
		if (type === 'app') {
			const isValid =
				content.validation_status.file_exists &&
				content.validation_status.registry_valid &&
				content.validation_status.path_exists;
			return !isValid;
		}

		if (type === 'tool') {
			const isToolValid =
				content.validation_status.file_exists && content.validation_status.path_exists;
			return !isToolValid;
		}

		return false;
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

			<DropdownMenu.Root bind:open={contextMenuOpen}>
				<DropdownMenu.Trigger>
					<Button variant="outline" size="icon" class="size-8">
						<MoreVertical class="size-4" />
					</Button>
				</DropdownMenu.Trigger>
				<DropdownMenu.Content class="w-48">
					{#each menuItems() as menuItem}
						{#if menuItem.visible}
							<DropdownMenu.Item
								onclick={() => {
									menuItem.command();
									contextMenuOpen = false;
								}}
								class="flex items-center gap-2"
							>
								<menuItem.icon class="size-4" />
								{menuItem.label}
							</DropdownMenu.Item>
						{/if}
					{/each}
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</div>
	</Card.Content>
</Card.Root>

<Validation bind:this={validationRef} {item} on:loadLibrary={() => dispatch('loadLibrary')} />
