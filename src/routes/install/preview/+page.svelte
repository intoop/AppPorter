<script lang="ts">
	import { goto } from '$app/navigation';
	import ArchiveSelect from '$lib/components/archive-select.svelte';
	import { Button } from '$lib/components/ui/button';
	import { installConfig } from '$lib/stores/install_config';
	import { exec } from '$lib/utils/exec';
	import AppWindow from '@lucide/svelte/icons/app-window';
	import FileSliders from '@lucide/svelte/icons/file-sliders';
	import FileTerminal from '@lucide/svelte/icons/file-terminal';
	import { onMount } from 'svelte';
	import { installRoute } from '../store';

	onMount(() => {
		$installRoute = '/install/preview';
	});

	let selectedPath = $state('');
	let isLoading = $state(false);

	function handleNoExecutable() {
		$installConfig.zip_path = selectedPath;
		goto('/install/config/tool');
	}

	async function handleSelectAsInstaller() {
		await exec('RunInstaller', {
			path: {
				zip_path: $installConfig.zip_path,
				executable_path: selectedPath,
				password: $installConfig.archive_password
			}
		});
		goto('/install/home');
	}

	function handleSelect() {
		$installConfig.zip_path = selectedPath;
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
							<div
								class="size-4 animate-spin rounded-full border-2 border-white border-t-transparent"
							></div>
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
