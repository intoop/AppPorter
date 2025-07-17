<script lang="ts">
	import type { InputType } from '#/InputType';
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import { Input } from '$lib/components/ui/input';
	import { installConfig } from '$lib/stores/install_config';
	import { exec } from '$lib/utils/exec';
	import Archive from '@lucide/svelte/icons/archive';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import { invoke } from '@tauri-apps/api/core';
	import { open } from '@tauri-apps/plugin-dialog';
	import { onMount } from 'svelte';
	import { installRoute } from '../store';

	onMount(() => {
		$installRoute = '/install/home';
		installConfig.reset();
	});

	let input = $state('');
	let inputError = $state(false);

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
			input = selected as string;
			inputError = false;
		}
	}

	async function handleContinueClick() {
		if (!input) return;

		const inputType = (await exec('DetermineInputType', {
			input
		})) as InputType;

		switch (inputType) {
			case 'Invalid':
				inputError = true;
				break;
			case 'Url':
				inputError = false;
				$installConfig.url = input;
				await invoke('exec', { cmd: { name: 'PreviewUrl', url: $installConfig.url } });
				break;
			case 'File':
				inputError = false;
				$installConfig.zip_path = input;
				goto('/install/preview');
		}
	}
</script>

<div class="flex h-full items-center justify-center p-6">
	<div class="mx-auto flex w-full max-w-3xl flex-col gap-8">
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
							bind:value={input}
							placeholder="Enter archive path or URL"
							class="h-9 flex-1 text-sm"
							data-invalid={inputError}
						/>
						<Button onclick={selectZipFile} variant="outline" class="h-9 px-4">
							<FolderOpen class="size-4" />
							Browse
						</Button>
					</div>
					<div class="flex justify-end gap-x-2">
						<Button
							onclick={handleContinueClick}
							disabled={!input}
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
