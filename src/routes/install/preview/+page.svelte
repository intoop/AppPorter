<script lang="ts">
	import { goto } from '$app/navigation';
	import ArchiveSelect from '$lib/components/archive/ArchiveSelect.svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Drawer from '$lib/components/ui/drawer/index.js';
	import { AppWindow, FileSliders, FileTerminal } from '@lucide/svelte';
	import { onMount } from 'svelte';
	import { installConfig, installRoute } from '../_store';
	import { commands } from '$lib/bindings';

	onMount(async () => {
		$installRoute = '/install/preview';
		if ($installConfig.archive_exe_path) {
			selectedPath = $installConfig.archive_exe_path;
			status = 'Idle';
		} else {
			status = 'Downloading';
			selectedPath = await commands.downloadFile($installConfig.url);
			status = 'Idle';
		}
	});

	let selectedPath = $state('');
	let isDrawerOpen = $state(false);
	let status = $state<'Loading' | 'Downloading' | 'Idle'>('Loading');

	function handleNoExecutable() {
		$installConfig.archive_exe_path = null;
		goto('/install/config');
	}

	async function handleSelectAsInstaller() {
		isDrawerOpen = true;
		await commands.runInstaller(
			$installConfig.archive_path,
			selectedPath,
			$installConfig.archive_password
		);
		isDrawerOpen = false;
		goto('/install/home');
	}

	function handleSelect() {
		$installConfig.archive_exe_path = selectedPath;
		goto('/install/config');
	}
</script>

<div class="flex h-full flex-col">
	<div class="min-h-0 flex-1">
		{#if status === 'Downloading'}
			<div class="flex h-full items-center justify-center">
				<div class="flex flex-col items-center gap-4">
					<div
						class="border-primary size-12 animate-spin rounded-full border-4 border-t-transparent"
					></div>
					<div class="text-center">
						<h2 class="text-xl font-semibold">Downloading...</h2>
						<p class="text-muted-foreground text-sm">
							Please wait while the file is being downloaded
						</p>
					</div>
				</div>
			</div>
		{:else if status === 'Loading'}
			<div class="flex h-full items-center justify-center">
				<div class="flex flex-col items-center gap-4">
					<div
						class="border-primary size-12 animate-spin rounded-full border-4 border-t-transparent"
					></div>
					<div class="text-center">
						<h2 class="text-xl font-semibold">Loading...</h2>
						<p class="text-muted-foreground text-sm">Preparing archive</p>
					</div>
				</div>
			</div>
		{:else}
			<ArchiveSelect
				archivePath={$installConfig.archive_path}
				filterOptions={[
					{ name: '.exe', icon: AppWindow, folderOnly: false, filterExtensions: ['exe'] },
					{
						name: 'Executable',
						icon: FileTerminal,
						folderOnly: false,
						filterExtensions: ['exe', 'bat', 'cmd', 'ps1', 'sh', 'jar']
					}
				]}
				selectExtensions={['*']}
				bind:selectedPath
			/>
		{/if}
	</div>

	<div class="px-4 pb-4">
		<div class="flex justify-between gap-2">
			<Button variant="outline" onclick={() => goto('/install/home')} class="h-8 text-sm"
				>Back</Button
			>

			<div class="flex gap-2">
				<Button
					variant="secondary"
					onclick={handleNoExecutable}
					class="h-8 text-sm"
					disabled={status === 'Downloading' || status === 'Loading'}
				>
					Skip
				</Button>

				<Button
					variant="outline"
					disabled={selectedPath === '' || status === 'Downloading' || status === 'Loading'}
					onclick={handleSelectAsInstaller}
					class="h-8 text-sm"
				>
					<FileSliders />
					Installer
				</Button>

				<Button
					variant="default"
					disabled={selectedPath === '' || status === 'Downloading' || status === 'Loading'}
					onclick={handleSelect}
					class="h-8 text-sm"
				>
					<div class="flex items-center gap-2">
						{#if status === 'Loading'}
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
