<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import type { ItemTypes } from '$lib/stores/library';
	import { library } from '$lib/stores/library';
	import { exec } from '$lib/utils/exec';
	import { Download, Edit, Folder, Play, Settings, Trash2 } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		selectedApp?: {
			id: string;
			url: string;
			type: ItemTypes;
			installed: boolean;
			details: {
				info?: {
					name: string;
					icon: string;
					publisher: string;
					version: string;
				};
				name?: string;
				config?: {
					current_user_only?: boolean;
					create_desktop_shortcut?: boolean;
					create_start_menu_shortcut?: boolean;
					create_registry_key?: boolean;
				};
				install_path?: string;
				full_path?: string;
				validation_status?: {
					file_exists?: boolean;
					registry_valid?: boolean;
					path_exists?: boolean;
				};
			};
		};
	}

	const { selectedApp }: Props = $props();
	const dispatch = createEventDispatcher<{ loadLibrary: void }>();

	let open = $state(false);

	const menuItems = $derived(() => {
		if (selectedApp?.type === 'url') {
			return [
				{
					label: 'Install',
					icon: Download,
					command: () => previewUrl(),
					visible: true
				},
				{
					label: 'Remove',
					icon: Trash2,
					command: () => removeUrl(),
					visible: true
				}
			];
		}

		const items = [
			{
				label: 'Install',
				icon: Download,
				command: () => previewUrl(),
				visible: selectedApp ? !selectedApp.installed : false
			},
			{
				label: 'Open',
				icon: Play,
				command: () => openApp(),
				visible: selectedApp ? selectedApp.installed && selectedApp.type === 'app' : false
			},
			{
				label: 'Open Install Folder',
				icon: Folder,
				command: () => openInstallFolder(),
				visible: selectedApp ? selectedApp.installed : false
			},
			{
				label: 'Open Registry',
				icon: Settings,
				command: () => openRegistry(),
				visible: selectedApp
					? selectedApp.installed &&
						selectedApp.type === 'app' &&
						selectedApp.details.config?.create_registry_key
					: false
			},
			{
				label: 'Modify',
				icon: Edit,
				command: () => handleModify(),
				visible: selectedApp
					? selectedApp.installed && (selectedApp.type === 'app' || selectedApp.type === 'tool')
					: false
			},
			{
				label:
					selectedApp?.type === 'tool' ? 'Delete' : selectedApp?.installed ? 'Uninstall' : 'Remove',
				icon: Trash2,
				command: () => handleUninstall(),
				visible: !!selectedApp
			}
		];
		return items;
	});

	function handleModify() {
		if (!selectedApp) return;
		// TODO: Handle modify through store
	}

	async function previewUrl() {
		if (!selectedApp) return;

		await exec('PreviewUrl', {
			url: selectedApp.url
		});
	}

	async function openApp() {
		if (!selectedApp) return;
		if (selectedApp.type === 'app') {
			await exec('OpenApp', {
				path: selectedApp.details.full_path
			});
		}
	}

	async function openInstallFolder() {
		if (!selectedApp) return;
		await exec('OpenFolder', {
			path: selectedApp.details.install_path
		});
	}

	async function openRegistry() {
		if (!selectedApp) return;
		if (selectedApp.type === 'app' && selectedApp.details.info) {
			await exec('OpenRegistry', {
				app_name: selectedApp.details.info.name,
				current_user_only: selectedApp.details.config?.current_user_only
			});
		}
	}

	async function removeUrl() {
		if (!selectedApp || selectedApp.type !== 'url') return;
		await library.remove(selectedApp.id);
		dispatch('loadLibrary');
	}

	async function handleUninstall() {
		if (!selectedApp) return;
		if (selectedApp.installed) {
			await library.executeUninstall(selectedApp.type, selectedApp.id);
		} else {
			await library.remove(selectedApp.id);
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
