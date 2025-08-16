<script lang="ts">
	import DirectorySelect from '$lib/components/archive/DirectorySelect.svelte';
	import InstallProgress from '$lib/components/progress/InstallProgress.svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Switch } from '$lib/components/ui/switch';
	import { installConfig } from '$lib/stores/install_config';
	import { settings } from '$lib/stores/settings';
	import { exec } from '$lib/utils/exec';
	import { FolderOpen, Settings, Wrench } from '@lucide/svelte';
	import { open } from '@tauri-apps/plugin-dialog';
	import { getContext, onMount } from 'svelte';
	import { installRoute } from '../../_store';

	const setProps = getContext<(props: { handleInstallClick: () => void }) => void>('setProps');

	let pathError = $state(false);
	let nameError = $state(false);

	let isDirectorySelectOpen = $state(false);
	let showInstallProgress = $state(false);

	onMount(() => {
		$installRoute = '/install/config/tool';

		$installConfig.tool_details.path.install_path = $settings.tool_install.install_path;
		$installConfig.tool_details.config.add_to_path = $settings.tool_install.add_to_path ? '' : null;

		if ($installConfig.zip_path && !$installConfig.tool_details.info.name) {
			const pathParts = $installConfig.zip_path.split('\\');
			const filename = pathParts[pathParts.length - 1];
			$installConfig.tool_details.info.name = filename.replace(/\.[^/.]+$/, '');
		}
	});

	async function selectInstallPath() {
		const selected = await open({ directory: true });
		if (selected) {
			$installConfig.tool_details.path.install_path = selected as string;
			pathError = false;
		}
	}

	function handleDirectorySelect(path: string) {
		$installConfig.tool_details.config.add_to_path = path;
	}

	async function handleInstallClick() {
		nameError = !$installConfig.tool_details.info.name;
		pathError = !$installConfig.tool_details.path.install_path;

		if (!nameError && !pathError) {
			try {
				const validatedPath = await exec<string>('ValidatePath', {
					path: $installConfig.tool_details.path.install_path
				});
				$installConfig.tool_details.path.install_path = `${validatedPath}\\${$installConfig.tool_details.info.name}`;
				showInstallProgress = true;
			} catch (error) {
				pathError = true;
			}
		}
	}

	const formattedToolPath = $derived(() => {
		if (!$installConfig.tool_details.path.install_path || !$installConfig.tool_details.info.name)
			return '';
		return `${$installConfig.tool_details.path.install_path}\\${$installConfig.tool_details.info.name}`;
	});

	setProps({
		handleInstallClick
	});
</script>

<div class="flex flex-col gap-4">
	<Card.Root>
		<Card.Header>
			<Card.Title class="flex items-center gap-2 text-lg font-semibold">
				<Wrench class="mr-2 size-4" />
				Tool Details
			</Card.Title>
			<Card.Description class="text-sm">
				Selected file: <span class="font-medium">{$installConfig.zip_path}</span>
			</Card.Description>
		</Card.Header>
		<Card.Content>
			<div class="flex flex-col gap-4">
				<div class="flex items-center gap-4">
					<Label for="tool-name" class="w-20">Name</Label>
					<Input
						id="tool-name"
						bind:value={$installConfig.tool_details.info.name}
						placeholder="Tool Name"
						class={`flex-1 ${nameError ? 'border-destructive' : ''}`}
					/>
				</div>
				<div class="flex items-center gap-4">
					<Label for="tool-path" class="w-20">Install Path</Label>
					<div class="flex flex-1 gap-2">
						<Input
							id="tool-path"
							bind:value={$installConfig.tool_details.path.install_path}
							placeholder="Install Path"
							class={`flex-1 ${pathError ? 'border-destructive' : ''}`}
						/>
						<Button variant="outline" size="icon" onclick={selectInstallPath}>
							<FolderOpen class="size-4" />
						</Button>
					</div>
				</div>
				{#if formattedToolPath}
					<div class="text-muted-foreground text-sm">
						Final path: {formattedToolPath()}
					</div>
				{/if}
			</div>
		</Card.Content>
	</Card.Root>

	<Card.Root>
		<Card.Header>
			<Card.Title class="flex items-center gap-2 text-lg font-semibold">
				<Settings class="mr-2 size-4" />
				Environment Settings
			</Card.Title>
		</Card.Header>
		<Card.Content>
			<div class="flex flex-col gap-4">
				<div class="flex flex-col gap-2">
					<div class="flex items-center justify-between">
						<Label>Add to PATH</Label>
						<Switch
							checked={$installConfig.tool_details.config.add_to_path !== null}
							onCheckedChange={(checked) => {
								if (checked) {
									$installConfig.tool_details.config.add_to_path = '';
								} else {
									$installConfig.tool_details.config.add_to_path = null;
								}
							}}
						/>
					</div>
					{#if $installConfig.tool_details.config.add_to_path !== null}
						<div class="ml-6">
							<div class="flex gap-2">
								<Input
									bind:value={$installConfig.tool_details.config.add_to_path}
									placeholder="PATH directory (optional)"
									class="flex-1"
								/>
								<Button
									variant="outline"
									size="icon"
									onclick={() => (isDirectorySelectOpen = true)}
								>
									<FolderOpen class="size-4" />
								</Button>
							</div>
						</div>
					{/if}
				</div>
			</div>
		</Card.Content>
	</Card.Root>
</div>

<DirectorySelect
	archivePath={$installConfig.zip_path}
	bind:open={isDirectorySelectOpen}
	onSelect={handleDirectorySelect}
/>

<InstallProgress bind:open={showInstallProgress} type="tool" />
