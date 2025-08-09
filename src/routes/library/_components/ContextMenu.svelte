<script lang="ts">
	import type { Item } from '#/Item';
	import { Button } from '$lib/components/ui/button';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import { library } from '$lib/stores/library';
	import { exec } from '$lib/utils/exec';
	import { Download, Edit, Folder, Play, Settings, Trash2 } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		item: Item | null;
	}
	const { item }: Props = $props();
	const { type, content } = item || { type: 'app', content: null };

	const dispatch = createEventDispatcher<{ loadLibrary: void }>();

	let open = $state(false);

	const menuItems = $derived(() => {
		if (!item || !content) return [];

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

	function handleModify() {
		if (!item) return;
		// TODO: Handle modify through store
	}

	async function previewUrl() {
		if (!item || !content) return;

		await exec('PreviewUrl', {
			url: content.url
		});
	}

	async function openApp() {
		if (!item || !content) return;
		if (type === 'app' && 'path' in content.details) {
			await exec('OpenApp', {
				path: content.details.path.full_path
			});
		}
	}

	async function openInstallFolder() {
		if (!item || !content) return;
		await exec('OpenFolder', {
			path: content.details.path.install_path
		});
	}

	async function openRegistry() {
		if (!item || !content) return;
		if (type === 'app' && content.details.info) {
			await exec('OpenRegistry', {
				app_name: content.details.info.name,
				current_user_only: content.details.current_user_only
			});
		}
	}

	async function handleUninstall() {
		if (!item || !content) return;
		if (content.installed) {
			await library.executeUninstall(item);
		} else {
			await library.remove(content.id);
		}
		dispatch('loadLibrary');
	}

	export function show() {
		open = true;
	}

	export function hide() {
		open = false;
	}
</script>

<DropdownMenu.Root bind:open>
	<DropdownMenu.Trigger>
		<Button variant="ghost" size="sm" class="h-8 w-8 p-0">
			<span class="sr-only">Open menu</span>
		</Button>
	</DropdownMenu.Trigger>
	<DropdownMenu.Content class="w-48">
		{#each menuItems() as menuItem}
			{#if menuItem.visible}
				<DropdownMenu.Item
					onclick={() => {
						menuItem.command();
						open = false;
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
