<script lang="ts">
	import { goto } from '$app/navigation';
	import ArchiveSelect from '$lib/components/archive-select.svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Drawer from '$lib/components/ui/drawer/index.js';
	import { installConfig } from '$lib/stores/install_config';
	import { exec } from '$lib/utils/exec';
	import AppWindow from '@lucide/svelte/icons/app-window';
	import FileSliders from '@lucide/svelte/icons/file-sliders';
	import FileTerminal from '@lucide/svelte/icons/file-terminal';
	import { onMount } from 'svelte';
	import { installRoute } from '../store';

	onMount(() => {
		if ($installConfig.archive_exe_path) {
			selectedPath = $installConfig.archive_exe_path;
		}
		$installRoute = '/install/preview';
	});

	let isDrawerOpen = $state(false);
	let selectedPath = $state('');
	let isLoading = $state(false);

	function handleNoExecutable() {
		$installConfig.archive_exe_path = selectedPath;
		goto('/install/config/tool');
	}

	async function handleSelectAsInstaller() {
		isDrawerOpen = true;
		await exec('RunInstaller', {
			path: {
				zip_path: $installConfig.zip_path,
				executable_path: selectedPath,
				password: $installConfig.archive_password
			}
		});
		isDrawerOpen = false;
		goto('/install/home');
	}

	function handleSelect() {
		$installConfig.archive_exe_path = selectedPath;
		goto('/install/config/app');
	}
</script>

<div class="flex h-full flex-col">
	<div class="min-h-0 flex-1">
		<ArchiveSelect
			archivePath={$installConfig.zip_path}
			filterOptions={[
				{ name: '.exe', icon: AppWindow, folderOnly: false, filterExtensions: ['exe'] },
				{
					name: 'Executable',
					icon: FileTerminal,
					folderOnly: false,
					filterExtensions: ['exe', 'bat', 'cmd', 'ps1', 'sh', 'jar']
				}
			]}
			bind:selectedPath
		/>
	</div>

	<div class="px-4 pb-4">
		<div class="flex justify-between gap-2">
			<Button variant="outline" onclick={() => goto('/install/home')} class="h-8 text-sm"
				>Back</Button
			>

			<div class="flex gap-2">
				<Button variant="secondary" onclick={handleNoExecutable} class="h-8 text-sm">Skip</Button>

				<Button
					variant="outline"
					disabled={selectedPath === ''}
					onclick={handleSelectAsInstaller}
					class="h-8 text-sm"
				>
					<FileSliders />
					Installer
				</Button>

				<Button
					variant="default"
					disabled={selectedPath === ''}
					onclick={handleSelect}
					class="h-8 text-sm"
				>
					<div class="flex items-center gap-2">
						{#if isLoading}
							<span
								class="size-4 animate-spin rounded-full border-2 border-white border-t-transparent"
							></span>
						{:else}
							<FileTerminal />
						{/if}
						<span>Main Exe</span>
					</div>
				</Button>
			</div>
		</div>
	</div>
</div>

<Drawer.Root bind:open={isDrawerOpen}>
	<Drawer.Content class="h-60">
		<div class="flex flex-col gap-4 p-6">
			<div class="flex items-center gap-3">
				<div
					class="border-primary size-6 animate-spin rounded-full border-2 border-t-transparent"
				></div>
				<h2 class="text-xl font-semibold">Running Installer</h2>
			</div>

			<div class="space-y-2">
				<p class="text-muted-foreground text-sm">Executing installer:</p>
				<p class="bg-muted rounded p-2 font-mono text-sm break-all">
					{selectedPath}
				</p>
			</div>

			<div class="space-y-2">
				<p class="text-muted-foreground text-sm">
					Please follow the installer instructions in the popup window.
				</p>
				<p class="text-muted-foreground text-xs">
					This window will close automatically when the installation is complete.
				</p>
			</div>
		</div>
	</Drawer.Content>
</Drawer.Root>
