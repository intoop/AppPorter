<script lang="ts">
	import type { App } from '#/App';
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Switch } from '$lib/components/ui/switch';
	import { modifyConfig } from '$lib/stores/modify_config';
	import { exec } from '$lib/utils/exec';
	import { FolderOpen, Image, RotateCcw, Settings, User, Users } from '@lucide/svelte';
	import { open } from '@tauri-apps/plugin-dialog';
	import { getContext, onMount } from 'svelte';

	const setProps =
		getContext<(props: { handleModifyClick: () => void; isLoading?: boolean }) => void>('setProps');

	let app = $state<App>({} as App);
	let isLoading = $state(true);

	let pathError = $state(false);
	let nameError = $state(false);
	let originalIcon = $state('');

	// Form fields
	let name = $state('');
	let icon = $state('');
	let publisher = $state('');
	let version = $state('');
	let customIcon = $state(false);
	let currentUserOnly = $state(true);
	let createDesktopShortcut = $state(false);
	let createRegistryKey = $state(false);
	let createStartMenuShortcut = $state(false);
	let addToPath = $state<string | null>(null);
	let parentInstallPath = $state('');

	const installModeOptions = [
		{ label: 'Current User', value: true, icon: User },
		{ label: 'All Users', value: false, icon: Users }
	];

	onMount(async () => {
		if (!$modifyConfig.active || $modifyConfig.item.type !== 'app') {
			goto('/library');
			return;
		}

		app = $modifyConfig.item.content;

		// Load current app data
		name = app.details.info.name;
		icon = app.details.info.icon;
		publisher = app.details.info.publisher;
		version = app.details.info.version;
		customIcon = app.details.config.custom_icon;
		currentUserOnly = app.details.current_user_only;
		createDesktopShortcut = app.details.config.create_desktop_shortcut;
		createRegistryKey = app.details.config.create_registry_key;
		createStartMenuShortcut = app.details.config.create_start_menu_shortcut;
		addToPath = app.details.config.add_to_path;
		parentInstallPath = app.details.path.install_path.replace(/\\[^\\]+$/, '');
		originalIcon = icon;

		isLoading = false;
		setProps({
			handleModifyClick,
			isLoading: false
		});
	});

	async function selectInstallPath() {
		const selected = await open({ directory: true });
		if (selected) {
			parentInstallPath = selected as string;
			pathError = false;
		}
	}

	async function selectIcon() {
		const selected = await open({
			filters: [{ name: 'Icon Files', extensions: ['ico', 'png', 'exe'] }]
		});
		if (selected) {
			if (!customIcon) {
				originalIcon = icon;
			}
			icon = await exec<string>('ConvertIconToBase64', {
				path: selected
			});
			customIcon = true;
		}
	}

	function restoreOriginalIcon() {
		icon = originalIcon;
		customIcon = false;
	}

	async function handleModifyClick() {
		nameError = !name;
		pathError = !parentInstallPath;

		let finalInstallPath = '';
		if (!pathError) {
			try {
				const validatedPath = await exec<string>('ValidatePath', { path: parentInstallPath });
				finalInstallPath = `${validatedPath}\\${name}`;
			} catch (error) {
				pathError = true;
				console.error('Path validation error:', error);
			}
		}

		if (nameError || pathError) return;

		try {
			const newApp: App = {
				id: app.id,
				timestamp_add: app.timestamp_add,
				timestamp_update: new Date().toISOString(),
				installed: true,
				url: app.url,
				archive_password: app.archive_password,
				details: {
					current_user_only: currentUserOnly,
					info: {
						name,
						icon,
						publisher,
						version
					},
					config: {
						custom_icon: customIcon,
						create_desktop_shortcut: createDesktopShortcut,
						create_start_menu_shortcut: createStartMenuShortcut,
						create_registry_key: createRegistryKey,
						add_to_path: addToPath
					},
					path: {
						install_path: finalInstallPath,
						full_path: app.details.path.full_path
					}
				},
				validation_status: app.validation_status,
				update_status: app.update_status
			};

			await exec('ModifyApp', { new_app: newApp, id: app.id });
			modifyConfig.reset();
			goto('/library');
		} catch (error) {
			console.error('Modify app error:', error);
		}
	}

	const formattedAppPath = $derived(() => {
		if (!parentInstallPath || !name) return '';
		return `${parentInstallPath}\\${name}`;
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
				Modify app: <span class="font-medium">{app.details?.info.name || 'Loading...'}</span>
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
							{#if icon}
								<img src={icon} alt="App Icon" class="size-12 object-contain" />
							{:else}
								<Image class="text-muted-foreground size-6" />
							{/if}
						</div>
						<Button variant="outline" size="sm" onclick={selectIcon}>
							<FolderOpen class="mr-2 size-4" />
							Browse
						</Button>
						{#if customIcon}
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
						bind:value={name}
						placeholder="App Name"
						class={`flex-1 ${nameError ? 'border-destructive' : ''}`}
					/>
				</div>
				<div class="flex items-center gap-4">
					<Label for="publisher" class="w-20">Publisher</Label>
					<Input
						id="publisher"
						bind:value={publisher}
						placeholder="Publisher (optional)"
						class="flex-1"
					/>
				</div>
				<div class="flex items-center gap-4">
					<Label for="version" class="w-20">Version</Label>
					<Input
						id="version"
						bind:value={version}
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
								variant={currentUserOnly === option.value ? 'default' : 'outline'}
								size="sm"
								onclick={() => {
									currentUserOnly = option.value;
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
							bind:value={parentInstallPath}
							placeholder="Install Path"
							class={`flex-1 ${pathError ? 'border-destructive' : ''}`}
						/>
						<Button variant="outline" size="icon" onclick={selectInstallPath}>
							<FolderOpen class="size-4" />
						</Button>
					</div>
				</div>
				{#if formattedAppPath()}
					<div class="text-muted-foreground text-sm">
						Final path: {formattedAppPath()}
					</div>
				{/if}
				<div class="flex flex-col gap-3">
					<div class="flex items-center justify-between">
						<Label>Desktop Shortcut</Label>
						<Switch bind:checked={createDesktopShortcut} />
					</div>
					<div class="flex items-center justify-between">
						<Label>Start Menu Shortcut</Label>
						<Switch bind:checked={createStartMenuShortcut} />
					</div>
					<div class="flex items-center justify-between">
						<Label>Registry Key</Label>
						<Switch bind:checked={createRegistryKey} />
					</div>
					<div class="flex flex-col gap-2">
						<div class="flex items-center justify-between">
							<Label>Add to PATH</Label>
							<Switch
								checked={addToPath !== null}
								onCheckedChange={(checked) => {
									if (checked) {
										addToPath = '';
									} else {
										addToPath = null;
									}
								}}
							/>
						</div>
						{#if addToPath !== null}
							<div class="ml-6">
								<div class="flex gap-2">
									<Input
										bind:value={addToPath}
										placeholder="PATH directory (optional)"
										class="flex-1"
									/>
								</div>
							</div>
						{/if}
					</div>
				</div>
			</div>
		</Card.Content>
	</Card.Root>
</div>
