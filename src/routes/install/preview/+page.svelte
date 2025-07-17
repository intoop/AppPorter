<script lang="ts">
	import { goto } from '$app/navigation';
	import ArchiveSelect from '$lib/components/archive-select.svelte';
	import { Button } from '$lib/components/ui/button';
	import { installConfig } from '$lib/stores/install_config';
	import AppWindow from '@lucide/svelte/icons/app-window';
	import Check from '@lucide/svelte/icons/check';
	import FileTerminal from '@lucide/svelte/icons/file-terminal';
	import { onMount } from 'svelte';
	import { installRoute } from '../store';

	onMount(() => {
		$installRoute = '/install/preview';
	});

	let selectedPath = $state('');
	let isLoading = $state(false);

	function handleNoExecutable() {
		// Handle no executable selection
	}

	function handleSelect() {
		// Handle main select action
	}

	function handleSelectAsInstaller() {
		// Handle select as installer action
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
				<Button variant="secondary" onclick={handleNoExecutable} class="h-8 text-sm">
					No Main Executable
				</Button>

				<Button
					variant="outline"
					disabled={selectedPath === ''}
					onclick={handleSelectAsInstaller}
					class="h-8 text-sm"
				>
					Select as Installer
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
							<Check />
						{/if}
						<span>Select as Main Executable</span>
					</div>
				</Button>
			</div>
		</div>
	</div>
</div>
