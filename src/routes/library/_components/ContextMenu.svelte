<script lang="ts">
	import type { Item } from '#/Item';
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import { library } from '$lib/stores/library';
	import { modifyConfig } from '$lib/stores/modify_config';
	import { exec } from '$lib/utils/exec';
	import { Download, Edit, Folder, MoreVertical, Play, Settings, Trash2 } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		item: Item;
		open: boolean;
	}
	let { item, open = $bindable(false) }: Props = $props();
	const { type, content } = item;

	const dispatch = createEventDispatcher<{ loadLibrary: void }>();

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
				visible: content.installed && type === 'app' && content.details.config.create_registry_key
			},
			{
				label: 'Modify',
				icon: Edit,
				command: () => handleModify(),
				visible: content.installed
			},
			{
				label: content.installed ? 'Uninstall' : 'Remove',
				icon: Trash2,
				command: () => handleUninstall(),
				visible: true
			}
		];
		return items;
	});

	async function handleModify() {
		$modifyConfig.active = true;
		$modifyConfig.item = item;
		goto('/library/modify');
	}

	async function previewUrl() {
		await exec('PreviewUrl', {
			url: content.url
		});
	}

	async function openApp() {
		if (type === 'app') {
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
		if (type === 'app') {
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
	}
</script>

<DropdownMenu.Root bind:open>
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
