<script lang="ts">
	import type { App } from '#/App';
	import type { Tool } from '#/Tool';
	import { Button } from '$lib/components/ui/button';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import type { ItemTypes } from '$lib/stores/library';
	import { library } from '$lib/stores/library';
	import { exec } from '$lib/utils/exec';
	import { Download, Edit, Folder, Play, Settings, Trash2 } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		type: ItemTypes;
		item: App | Tool;
	}

	const { type, item }: Props = $props();
	const dispatch = createEventDispatcher<{ loadLibrary: void }>();

	let open = $state(false);

	const menuItems = $derived(() => {
		const items = [
			{
				label: 'Install',
				icon: Download,
				command: () => previewUrl(),
				visible: item ? !item.installed : false
			},
			{
				label: 'Open',
				icon: Play,
				command: () => openApp(),
				visible: item ? item.installed && type === 'app' : false
			},
			{
				label: 'Open Install Folder',
				icon: Folder,
				command: () => openInstallFolder(),
				visible: item ? item.installed : false
			},
			{
				label: 'Open Registry',
				icon: Settings,
				command: () => openRegistry(),
				visible: item
					? item.installed &&
						type === 'app' &&
						'config' in item.details &&
						item.details.config?.create_registry_key
					: false
			},
			{
				label: 'Modify',
				icon: Edit,
				command: () => handleModify(),
				visible: item ? item.installed && (type === 'app' || type === 'tool') : false
			},
			{
				label: type === 'tool' ? 'Delete' : item?.installed ? 'Uninstall' : 'Remove',
				icon: Trash2,
				command: () => handleUninstall(),
				visible: !!item
			}
		];
		return items;
	});

	function handleModify() {
		if (!item) return;
		// TODO: Handle modify through store
	}

	async function previewUrl() {
		if (!item) return;

		await exec('PreviewUrl', {
			url: item.url
		});
	}

	async function openApp() {
		if (!item) return;
		if (type === 'app' && 'full_path' in item.details) {
			await exec('OpenApp', {
				path: item.details.full_path
			});
		}
	}

	async function openInstallFolder() {
		if (!item) return;
		await exec('OpenFolder', {
			path: item.details.install_path
		});
	}

	async function openRegistry() {
		if (!item) return;
		const app = item as App;
		if (type === 'app' && app.details.info) {
			await exec('OpenRegistry', {
				app_name: app.details.info.name,
				current_user_only: app.details.current_user_only
			});
		}
	}

	async function handleUninstall() {
		if (!item) return;
		if (item.installed) {
			await library.executeUninstall(type, item.id);
		} else {
			await library.remove(item.id);
		}
		dispatch('loadLibrary');
	}

	export function show() {
		open = true;
	}
</script>

<DropdownMenu.Root bind:open>
	<DropdownMenu.Trigger>
		<Button variant="ghost" size="sm" class="h-8 w-8 p-0">
			<span class="sr-only">Open menu</span>
		</Button>
	</DropdownMenu.Trigger>
	<DropdownMenu.Content class="w-48">
		{#each menuItems() as item}
			{#if item.visible}
				<DropdownMenu.Item onclick={item.command} class="flex items-center gap-2">
					<item.icon class="size-4" />
					{item.label}
				</DropdownMenu.Item>
			{/if}
		{/each}
	</DropdownMenu.Content>
</DropdownMenu.Root>
