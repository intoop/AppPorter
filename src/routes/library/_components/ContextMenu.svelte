<script lang="ts">
	import type { LibraryApp } from '#/LibraryApp';
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import { library } from '$lib/stores/library';
	import { modifyConfig } from '$lib/stores/modify_config';
	import { exec } from '$lib/utils/exec';
	import { Edit, Folder, MoreVertical, Play, Settings, Trash2 } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		item: LibraryApp;
		open: boolean;
	}
	let { item, open = $bindable(false) }: Props = $props();

	const hasExe = $derived(() => item.exe_path !== null);

	const dispatch = createEventDispatcher<{ loadLibrary: void }>();

	const menuItems = $derived(() => {
		const items = [
			{
				label: 'Open',
				icon: Play,
				command: () => openApp(),
				visible: hasExe()
			},
			{
				label: 'Open Install Folder',
				icon: Folder,
				command: () => openInstallFolder(),
				visible: true
			},
			{
				label: 'Open Registry',
				icon: Settings,
				command: () => openRegistry(),
				visible: hasExe() && item.config.registry_key
			},
			{
				label: 'Modify',
				icon: Edit,
				command: () => handleModify(),
				visible: true
			},
			{
				label: 'Uninstall',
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

	async function openApp() {
		if (hasExe()) {
			console.log(`${item.library_path}\\${item.id}\\Contents\\${item.exe_path}`);
			await exec('OpenApp', {
				path: `${item.library_path}\\${item.id}\\Contents\\${item.exe_path}`
			});
		}
	}

	async function openInstallFolder() {
		await exec('OpenFolder', {
			path: `${item.library_path}\\${item.id}\\Contents`
		});
	}

	async function openRegistry() {
		if (hasExe()) {
			await exec('OpenRegistry', {
				app_name: item.info.name,
				install_scope: item.install_scope
			});
		}
	}

	async function handleUninstall() {
		await library.uninstall(item.id);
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
