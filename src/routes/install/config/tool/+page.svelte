<script lang="ts">
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Switch } from '$lib/components/ui/switch';
	import { installConfig } from '$lib/stores/install_config';
	import { settings } from '$lib/stores/settings';
	import { showError } from '$lib/utils/error';
	import { exec } from '$lib/utils/exec';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import Install from '@lucide/svelte/icons/package-plus';
	import Settings from '@lucide/svelte/icons/settings';
	import { open } from '@tauri-apps/plugin-dialog';
	import { getContext, onMount } from 'svelte';

	const setLayoutProps = getContext<(props: any) => void>('setLayoutProps');

	let parentInstallPath = $state('');
	let pathError = $state(false);
	let nameError = $state(false);

	const formattedFinalPath = $derived(() => {
		const parentPath = parentInstallPath;
		const toolName = $installConfig.tool_details.name;

		return `${parentPath}\\${toolName}`;
	});

	onMount(async () => {
		parentInstallPath = $settings.tool_install.install_path;
		$installConfig.tool_details.add_to_path[0] = $settings.tool_install.add_to_path;

		if ($installConfig.zip_path) {
			const pathParts = $installConfig.zip_path.split('\\');
			const filename = pathParts[pathParts.length - 1];
			$installConfig.tool_details.name = filename.replace(/\.[^/.]+$/, '');
		}
	});

	async function selectExtractPath() {
		const selected = await open({
			directory: true,
			multiple: false
		});
		if (selected) {
			parentInstallPath = String(selected);
			pathError = false;
		}
	}

	async function selectPathDirectory() {
		const selected = await open({
			directory: true,
			multiple: false
		});
		if (selected) {
			$installConfig.tool_details.add_to_path[1] = String(selected);
		}
	}

	async function handleInstallClick() {
		pathError = false;
		nameError = false;

		nameError = !$installConfig.tool_details.name;
		pathError = !parentInstallPath;

		try {
			const validatedPath = await exec<string>('ValidatePath', {
				path: parentInstallPath
			});
			parentInstallPath = validatedPath;
			$installConfig.tool_details.install_path = formattedFinalPath();
		} catch (error) {
			console.error(error);
			showError(error);
			pathError = true;
		}

		if (nameError || pathError) {
			return;
		}

		try {
			await exec('ValidatePath', {
				path: parentInstallPath
			});

			if (confirm(`Confirm installation of ${$installConfig.tool_details.name}?`)) {
				goto('/install/progress/tool');
			}
		} catch (error) {
			if (error === 'Directory is not empty') {
				if (confirm(`Directory is not empty. Force install ${$installConfig.tool_details.name}?`)) {
					goto('/install/progress/tool');
				}
			} else {
				console.error(error);
				showError(error);
			}
		}
	}

	setLayoutProps({
		backPath: '/',
		actionButton: {
			text: 'Install',
			icon: Install,
			onclick: handleInstallClick
		}
	});
</script>

<div class="flex flex-col gap-4">
	<Card.Root>
		<Card.Header>
			<Card.Title class="flex items-center gap-2 text-lg font-semibold">
				<Settings class="mr-2 size-4" />
				Tool Installation Configuration
			</Card.Title>
			<Card.Description>
				Selected file: <span class="font-medium break-all">{$installConfig.zip_path}</span>
			</Card.Description>
		</Card.Header>
		<Card.Content>
			<div class="flex flex-col gap-4">
				<div class="flex flex-col gap-2">
					<Label for="tool-name" class="mb-1">Tool Name</Label>
					<Input
						id="tool-name"
						bind:value={$installConfig.tool_details.name}
						placeholder="Tool Name"
						class={nameError ? 'border-red-500' : ''}
					/>
				</div>

				<div class="flex flex-col gap-2">
					<Label for="install-path" class="mb-1">Installation Path</Label>
					<div class="flex items-center gap-2">
						<Input
							id="install-path"
							bind:value={parentInstallPath}
							placeholder="Browse for installation path"
							class={`flex-1 ${pathError ? 'border-red-500' : ''}`}
							oninput={() => (pathError = false)}
						/>
						<Button onclick={selectExtractPath} variant="outline" size="icon" class="shrink-0">
							<FolderOpen class="size-4" />
						</Button>
					</div>
					{#if formattedFinalPath()}
						<div class="text-muted-foreground text-xs">
							Final path: {formattedFinalPath()}
						</div>
					{/if}
				</div>

				<div class="flex flex-col gap-2">
					<Label class="mb-1 text-sm font-medium">Environment Settings</Label>
					<div class="ml-4 flex flex-col gap-3">
						<div class="flex items-center justify-between">
							<Label class="text-sm">Add to PATH</Label>
							<Switch bind:checked={$installConfig.tool_details.add_to_path[0]} />
						</div>
						{#if $installConfig.tool_details.add_to_path[0]}
							<div class="ml-6 flex items-center gap-2">
								<Input
									bind:value={$installConfig.tool_details.add_to_path[1]}
									placeholder="Select path directory"
									class="flex-1"
								/>
								<Button
									onclick={selectPathDirectory}
									variant="outline"
									size="icon"
									class="shrink-0"
								>
									<FolderOpen class="size-4" />
								</Button>
							</div>
						{/if}
					</div>
				</div>
			</div>
		</Card.Content>
	</Card.Root>
</div>
