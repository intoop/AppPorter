<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import { Input } from '$lib/components/ui/input';
	import { exec } from '$lib/utils/exec';
	import Archive from '@lucide/svelte/icons/archive';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import { invoke } from '@tauri-apps/api/core';
	import { open } from '@tauri-apps/plugin-dialog';
	import { writable } from 'svelte/store';

	const installConfig = writable({ zip_path: '' });
	const inputError = writable(false);

	async function selectZipFile() {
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
			installConfig.update((c) => ({ ...c, zip_path: selected as string }));
			inputError.set(false);
		}
	}

	async function handleContinueClick() {
		let zip_path = '';
		installConfig.subscribe((c) => {
			zip_path = c.zip_path;
		})();
		if (!zip_path) return;
		type InputType = 'Url' | 'File' | 'Invalid';
		const inputType = (await exec('DetermineInputType', { input: zip_path })) as InputType;
		if (inputType === 'Invalid') {
			inputError.set(true);
			return;
		}
		if (inputType === 'Url') {
			await invoke('exec', { cmd: { name: 'PreviewUrl', url: zip_path } });
		} else {
		}
	}
</script>

<div class="flex h-full items-center justify-center p-6">
	<div class="mx-auto flex w-full max-w-5xl flex-col gap-8">
		<Card.Root>
			<Card.Header>
				<Card.Title class="flex items-center gap-2 text-lg font-semibold">
					<Archive class="mr-2 size-4" />
					Enter archive path or URL
				</Card.Title>
			</Card.Header>
			<Card.Content>
				<div class="flex flex-col gap-6">
					<div class="flex items-center gap-2">
						<Input
							bind:value={$installConfig.zip_path}
							placeholder="Enter archive path or URL"
							class="h-9 flex-1 text-sm"
							data-invalid={$inputError}
						/>
						<Button onclick={selectZipFile} variant="outline" class="h-9 px-4">
							<FolderOpen class="size-4" />
							Browse
						</Button>
					</div>
					<div class="flex justify-end gap-x-2">
						<Button
							onclick={handleContinueClick}
							disabled={!$installConfig.zip_path}
							class="h-9 px-6"
							variant="default"
						>
							<ChevronRight class="mr-2 size-4" />
							Continue
						</Button>
					</div>
				</div>
			</Card.Content>
		</Card.Root>
	</div>
</div>
