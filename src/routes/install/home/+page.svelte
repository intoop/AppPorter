<script lang="ts">
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import { Input } from '$lib/components/ui/input';
	import { exec } from '$lib/utils/exec';
	import { ChevronRight, Download, FolderOpen, HardDriveIcon } from '@lucide/svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { open } from '@tauri-apps/plugin-dialog';
	import { onMount } from 'svelte';
	import { installConfig, installConfigService } from '../_store';

	onMount(() => {
		installConfigService.reset();
	});

	let pathInput = $state('');
	let urlInput = $state('');

	let fileError = $state(false);
	let urlError = $state(false);

	async function selectArchiveFile() {
		const selected = await open({
			multiple: false,
			directory: false,
			filters: [
				{
					name: 'Archive',
					extensions: ['zip', '7z', 'rar', 'tar', 'gz', 'bz2', 'xz', 'cab']
				}
			]
		});
		if (selected) {
			pathInput = selected;
			fileError = false;
		}
	}

	async function handleFileClick() {
		const isValid = (await exec('ValidateFilePath', {
			input: pathInput
		})) as boolean;

		if (isValid) {
			fileError = false;
			$installConfig.archive_path = pathInput;
			goto('/install/preview');
		} else {
			fileError = true;
		}
	}

	async function handleUrlClick() {
		const isValid = (await exec('ValidateUrl', {
			input: urlInput
		})) as boolean;

		if (isValid) {
			urlError = false;
			$installConfig.url = urlInput;
			await invoke('exec', { cmd: { name: 'PreviewUrl', url: $installConfig.url } });
		} else {
			urlError = true;
		}
	}
</script>

<div class="flex h-full flex-col items-center justify-center overflow-y-auto p-4">
	<div class="flex w-full max-w-2xl flex-col gap-4">
		<Card.Root>
			<Card.Header>
				<Card.Title class="flex items-center gap-2 text-lg font-semibold">
					<HardDriveIcon class="mr-2 size-4" />
					Install from Local File
				</Card.Title>
			</Card.Header>
			<Card.Content>
				<div class="flex flex-col gap-4">
					<div class="flex items-center gap-2">
						<Input
							bind:value={pathInput}
							placeholder="Select or enter archive file path..."
							class="flex-1"
							data-invalid={fileError}
						/>
						<Button onclick={selectArchiveFile} variant="outline" size="icon" class="shrink-0">
							<FolderOpen class="size-4" />
						</Button>
					</div>
					<div class="flex justify-end">
						<Button onclick={handleFileClick} disabled={!pathInput} class="flex items-center gap-2">
							<ChevronRight class="size-4" />
							Continue
						</Button>
					</div>
				</div>
			</Card.Content>
		</Card.Root>

		<Card.Root>
			<Card.Header>
				<Card.Title class="flex items-center gap-2 text-lg font-semibold">
					<Download class="mr-2 size-4" />
					Download from URL
				</Card.Title>
			</Card.Header>
			<Card.Content>
				<div class="flex flex-col gap-4">
					<div class="flex items-center gap-2">
						<Input
							bind:value={urlInput}
							placeholder="Enter download URL (https://...)..."
							class="flex-1"
							data-invalid={urlError}
						/>
					</div>
					<div class="flex justify-end">
						<Button onclick={handleUrlClick} disabled={!urlInput} class="flex items-center gap-2">
							<ChevronRight class="size-4" />
							Continue
						</Button>
					</div>
				</div>
			</Card.Content>
		</Card.Root>
	</div>
</div>
