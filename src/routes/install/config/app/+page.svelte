<script lang="ts">
	import type { ExeDetails } from '#/ExeDetails';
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
	import { FolderOpen, Image, RotateCcw, Settings, User, Users } from '@lucide/svelte';
	import { open } from '@tauri-apps/plugin-dialog';
	import { getContext, onMount } from 'svelte';
	import { installRoute } from '../../_store';

	let isLoading = $state(true);

	let isDirectorySelectOpen = $state(false);
	let showInstallProgress = $state(false);

	onMount(async () => {
		$installRoute = '/install/config/app';

		updateConfig();

		setProps({
			handleInstallClick,
			isLoading: true
		});

		if (
			$installConfig.app_details.info.name === '' &&
			$installConfig.app_details.info.icon === ''
		) {
			const details = await exec<ExeDetails>('GetDetails', {
				path: {
					zip_path: $installConfig.zip_path,
					executable_path: $installConfig.archive_exe_path,
					password: $installConfig.archive_password
				}
			});

			$installConfig.app_details.info.name = details.product_name;
			$installConfig.app_details.info.version = details.version;
			$installConfig.app_details.info.publisher = details.copyright;
			$installConfig.app_details.info.icon = details.icon_data_url;
		}

		isLoading = false;
		setProps({
			handleInstallClick,
			isLoading: false
		});
	});

	const setProps =
		getContext<(props: { handleInstallClick: () => void; isLoading?: boolean }) => void>(
			'setProps'
		);

	let pathError = $state(false);
	let nameError = $state(false);
	let originalIcon = $installConfig.app_details.info.icon;

	const installModeOptions = [
		{ label: 'Current User', value: true, icon: User },
		{ label: 'All Users', value: false, icon: Users }
	];

	$effect(() => {
		if (!$installConfig.app_details.config.custom_icon) {
			originalIcon = $installConfig.app_details.info.icon;
		}
	});

	function updateConfig() {
		const src = $installConfig.app_details.current_user_only
			? $settings.app_install.current_user
			: $settings.app_install.all_users;
		$installConfig.app_details.config.create_desktop_shortcut = src.create_desktop_shortcut;
		$installConfig.app_details.config.create_registry_key = src.create_registry_key;
		$installConfig.app_details.config.create_start_menu_shortcut = src.create_start_menu_shortcut;
		$installConfig.app_details.config.add_to_path = src.add_to_path ? '' : null;
		$installConfig.app_details.path.install_path = src.install_path;
	}

	async function selectInstallPath() {
		const selected = await open({ directory: true });
		if (selected) {
			$installConfig.app_details.path.install_path = selected as string;
		}
	}

	async function selectIcon() {
		const selected = await open({
			filters: [{ name: 'Icon Files', extensions: ['ico', 'png', 'exe'] }]
		});
		if (selected) {
			if (!$installConfig.app_details.config.custom_icon) {
				originalIcon = $installConfig.app_details.info.icon;
			}
			$installConfig.app_details.info.icon = await exec<string>('ConvertIconToBase64', {
				path: selected
			});
			$installConfig.app_details.config.custom_icon = true;
		}
	}

	function restoreOriginalIcon() {
		$installConfig.app_details.info.icon = originalIcon;
		$installConfig.app_details.config.custom_icon = false;
	}

	function handleDirectorySelect(path: string) {
		$installConfig.app_details.config.add_to_path = path;
	}

	async function handleInstallClick() {
		nameError = !$installConfig.app_details.info.name;
		pathError = !$installConfig.app_details.path.install_path;

		if (!nameError && !pathError) {
			try {
				const validatedPath = await exec<string>('ValidatePath', {
					path: $installConfig.app_details.path.install_path
				});
				$installConfig.app_details.path.install_path = `${validatedPath}\\${$installConfig.app_details.info.name}`;
				showInstallProgress = true;
			} catch (error) {
				pathError = true;
			}
		}
	}

	const formattedAppPath = $derived(() => {
		if (!$installConfig.app_details.path.install_path || !$installConfig.app_details.info.name)
			return '';
		return `${$installConfig.app_details.path.install_path}\\${$installConfig.app_details.info.name}`;
	});
</script>

<div class="flex flex-col gap-4">
	<Card.Root class="relative">
		<Card.Header>
			<Card.Title class="flex items-center gap-2 text-lg font-semibold">
				<Settings class="mr-2 size-4" />
				App Details
			</Card.Title>
			<Card.Description class="text-sm">
				Selected file: <span class="font-medium">{$installConfig.zip_path}</span>
				<br />Executable path: <span class="font-medium">{$installConfig.archive_exe_path}</span>
			</Card.Description>
		</Card.Header>
		<Card.Content>
			{#if isLoading}
				<div
					class="bg-background/80 absolute inset-0 z-10 flex items-center justify-center rounded-lg backdrop-blur-sm"
				>
					<div class="flex flex-col items-center gap-4">
						<div
							class="border-muted border-t-primary size-8 animate-spin rounded-full border-4"
						></div>
						<p class="text-muted-foreground text-sm">Loading app details...</p>
					</div>
				</div>
			{/if}
			<div class="flex flex-col gap-4">
				<div class="flex items-center gap-4">
					<Label class="w-20">Icon</Label>
					<div class="flex items-center gap-2">
						<div class="flex size-12 items-center justify-center overflow-hidden rounded-lg border">
							{#if $installConfig.app_details.info.icon}
								<img
									src={$installConfig.app_details.info.icon}
									alt="App Icon"
									class="size-12 object-contain"
								/>
							{:else}
								<Image class="text-muted-foreground size-6" />
							{/if}
						</div>
						<Button variant="outline" size="sm" onclick={selectIcon}>
							<FolderOpen class="mr-2 size-4" />
							Browse
						</Button>
						{#if $installConfig.app_details.config.custom_icon}
							<Button variant="outline" size="sm" onclick={restoreOriginalIcon}>
								<RotateCcw class="mr-2 size-4" />
								Restore
							</Button>
						{/if}
					</div>
				</div>
				<div class="flex items-center gap-4">
					<Label for="name" class="w-20">Name</Label>
					<Input
						id="name"
						bind:value={$installConfig.app_details.info.name}
						placeholder="App Name"
						class={`flex-1 ${nameError ? 'border-destructive' : ''}`}
					/>
				</div>
				<div class="flex items-center gap-4">
					<Label for="publisher" class="w-20">Publisher</Label>
					<Input
						id="publisher"
						bind:value={$installConfig.app_details.info.publisher}
						placeholder="Publisher (optional)"
						class="flex-1"
					/>
				</div>
				<div class="flex items-center gap-4">
					<Label for="version" class="w-20">Version</Label>
					<Input
						id="version"
						bind:value={$installConfig.app_details.info.version}
						placeholder="Version (optional)"
						class="flex-1"
					/>
				</div>
			</div>
		</Card.Content>
	</Card.Root>
	<Card.Root>
		<Card.Header>
			<Card.Title class="flex items-center gap-2 text-lg font-semibold">
				<Settings class="mr-2 size-4" />
				Install Options
			</Card.Title>
		</Card.Header>
		<Card.Content>
			<div class="flex flex-col gap-4">
				<div class="flex flex-col gap-2">
					<Label>Install Mode</Label>
					<div class="flex gap-2">
						{#each installModeOptions as option}
							<Button
								variant={$installConfig.app_details.current_user_only === option.value
									? 'default'
									: 'outline'}
								size="sm"
								onclick={() => {
									$installConfig.app_details.current_user_only = option.value;
									updateConfig();
								}}
								class="flex items-center gap-2"
							>
								<option.icon class="size-4" />
								{option.label}
							</Button>
						{/each}
					</div>
				</div>
				<div class="flex items-center gap-4">
					<Label for="install-path" class="w-24">Install Path</Label>
					<div class="flex flex-1 gap-2">
						<Input
							id="install-path"
							bind:value={$installConfig.app_details.path.install_path}
							placeholder="Install Path"
							class={`flex-1 ${pathError ? 'border-destructive' : ''}`}
						/>
						<Button variant="outline" size="icon" onclick={selectInstallPath}>
							<FolderOpen class="size-4" />
						</Button>
					</div>
				</div>
				{#if formattedAppPath}
					<div class="text-muted-foreground text-sm">
						Final path: {formattedAppPath()}
					</div>
				{/if}
				<div class="flex flex-col gap-3">
					<div class="flex items-center justify-between">
						<Label>Desktop Shortcut</Label>
						<Switch bind:checked={$installConfig.app_details.config.create_desktop_shortcut} />
					</div>
					<div class="flex items-center justify-between">
						<Label>Start Menu Shortcut</Label>
						<Switch bind:checked={$installConfig.app_details.config.create_start_menu_shortcut} />
					</div>
					<div class="flex items-center justify-between">
						<Label>Registry Key</Label>
						<Switch bind:checked={$installConfig.app_details.config.create_registry_key} />
					</div>
					<div class="flex flex-col gap-2">
						<div class="flex items-center justify-between">
							<Label>Add to PATH</Label>
							<Switch
								checked={$installConfig.app_details.config.add_to_path !== null}
								onCheckedChange={(checked) => {
									if (checked) {
										$installConfig.app_details.config.add_to_path = '';
									} else {
										$installConfig.app_details.config.add_to_path = null;
									}
								}}
							/>
						</div>
						{#if $installConfig.app_details.config.add_to_path !== null}
							<div class="ml-6">
								<div class="flex gap-2">
									<Input
										bind:value={$installConfig.app_details.config.add_to_path}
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
			</div>
		</Card.Content>
	</Card.Root>
</div>

<DirectorySelect
	archivePath={$installConfig.zip_path}
	bind:open={isDirectorySelectOpen}
	onSelect={handleDirectorySelect}
/>

<InstallProgress bind:open={showInstallProgress} type="app" />
