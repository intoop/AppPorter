<script lang="ts">
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import { Checkbox } from '$lib/components/ui/checkbox';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { showError } from '$lib/utils/error';
	import { exec } from '$lib/utils/exec';
	import Download from '@lucide/svelte/icons/download';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import Image from '@lucide/svelte/icons/image';
	import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
	import Settings from '@lucide/svelte/icons/settings';
	import User from '@lucide/svelte/icons/user';
	import Users from '@lucide/svelte/icons/users';
	import { open } from '@tauri-apps/plugin-dialog';
	import { getContext } from 'svelte';

	const setProps = getContext<(props: { handleInstallClick: () => void }) => void>('setProps');

	let archiveExePath = $state('');
	let zipPath = $state('');

	let appDetails = $state({
		info: {
			name: '',
			icon: '',
			publisher: '',
			version: ''
		},
		config: {
			custom_icon: false,
			create_desktop_shortcut: true,
			create_registry_key: true,
			create_start_menu_shortcut: true,
			add_to_path: false
		},
		current_user_only: true,
		install_path: ''
	});

	let originalIcon = $state('');
	let pathError = $state(false);
	let nameError = $state(false);

	const installModeOptions = [
		{ label: 'Current User', value: true, icon: User },
		{ label: 'All Users', value: false, icon: Users }
	];

	const formattedAppPath = $derived(() => {
		if (!appDetails.install_path || !appDetails.info.name) return '';
		return `${appDetails.install_path}\\${appDetails.info.name}`;
	});

	function updateConfig(isCurrentUser: boolean) {
		if (isCurrentUser) {
			appDetails.config.create_desktop_shortcut = true;
			appDetails.config.create_registry_key = true;
			appDetails.config.create_start_menu_shortcut = true;
			appDetails.config.add_to_path = false;
			appDetails.install_path = 'C:\\Users\\AppPorter\\Apps';
		} else {
			appDetails.config.create_desktop_shortcut = true;
			appDetails.config.create_registry_key = true;
			appDetails.config.create_start_menu_shortcut = true;
			appDetails.config.add_to_path = false;
			appDetails.install_path = 'C:\\Program Files\\AppPorter';
		}
	}

	async function selectInstallPath() {
		const selected = await open({
			directory: true,
			multiple: false
		});
		if (selected) {
			appDetails.install_path = String(selected);
			pathError = false;
		}
	}

	function handleInstallModeChange(value: boolean) {
		appDetails.current_user_only = value;
		updateConfig(value);
	}

	async function selectIcon() {
		const selected = await open({
			multiple: false,
			filters: [{ name: 'Icon Files', extensions: ['ico', 'png', 'exe'] }]
		});
		if (selected) {
			if (!appDetails.config.custom_icon) {
				originalIcon = appDetails.info.icon;
			}
			appDetails.info.icon = await exec<string>('ConvertIconToBase64', { path: selected });
			appDetails.config.custom_icon = true;
		}
	}

	function restoreOriginalIcon() {
		appDetails.info.icon = originalIcon;
		appDetails.config.custom_icon = false;
	}

	async function handleInstallClick() {
		pathError = false;
		nameError = false;

		nameError = !appDetails.info.name;
		pathError = !appDetails.install_path;

		if (nameError || pathError) {
			return;
		}

		try {
			const validatedPath = await exec<string>('ValidatePath', { path: appDetails.install_path });
			appDetails.install_path = `${validatedPath}\\${appDetails.info.name}`;

			await exec('CheckPathEmpty', { path: appDetails.install_path });

			goto('/install/progress');
		} catch (error) {
			if (error === 'Directory is not empty') {
				if (confirm(`Directory is not empty. Force install ${appDetails.info.name}?`)) {
					goto('/install/progress');
				}
			} else {
				console.error(error);
				showError(error);
				pathError = true;
			}
		}
	}

	updateConfig(appDetails.current_user_only);

	setProps({
		handleInstallClick
	});
</script>

<div class="flex flex-col gap-4">
	<Card.Root>
		<Card.Header>
			<Card.Title class="flex items-center gap-2 text-lg font-semibold">
				<Download class="mr-2 size-4" />
				App Installation Details
			</Card.Title>
			<Card.Description class="text-muted-foreground text-sm">
				<div class="space-y-1">
					<div>Selected file: <span class="font-medium break-all">{zipPath}</span></div>
					<div>Executable path: <span class="font-medium break-all">{archiveExePath}</span></div>
				</div>
			</Card.Description>
		</Card.Header>
		<Card.Content>
			<div class="flex flex-col gap-4">
				<div class="flex items-center gap-4">
					<Label class="w-20 text-sm font-medium">Icon</Label>
					<div class="flex items-center gap-3">
						<div
							class="bg-muted flex size-12 items-center justify-center overflow-hidden rounded-lg border"
						>
							{#if appDetails.info.icon}
								<img src={appDetails.info.icon} class="size-12 object-contain" alt="App Icon" />
							{:else}
								<Image class="text-muted-foreground size-6" />
							{/if}
						</div>
						<div class="flex gap-2">
							<Button onclick={selectIcon} variant="outline" size="sm">
								<FolderOpen class="mr-2 size-4" />
								Browse
							</Button>
							{#if appDetails.config.custom_icon}
								<Button onclick={restoreOriginalIcon} variant="outline" size="sm">
									<RotateCcw class="mr-2 size-4" />
									Restore
								</Button>
							{/if}
						</div>
						{#if !appDetails.info.icon}
							<span class="text-muted-foreground text-xs">Icon will be extracted automatically</span
							>
						{/if}
					</div>
				</div>

				<div class="flex items-center gap-4">
					<Label for="app-name" class="w-20 text-sm font-medium">Name</Label>
					<Input
						id="app-name"
						bind:value={appDetails.info.name}
						placeholder="Application name"
						class={nameError ? 'border-destructive' : ''}
					/>
				</div>

				<div class="flex items-center gap-4">
					<Label for="publisher" class="w-20 text-sm font-medium">Publisher</Label>
					<Input
						id="publisher"
						bind:value={appDetails.info.publisher}
						placeholder="Publisher (optional)"
					/>
				</div>

				<div class="flex items-center gap-4">
					<Label for="version" class="w-20 text-sm font-medium">Version</Label>
					<Input
						id="version"
						bind:value={appDetails.info.version}
						placeholder="Version (optional)"
					/>
				</div>
			</div>
		</Card.Content>
	</Card.Root>

	<Card.Root>
		<Card.Header>
			<Card.Title class="flex items-center gap-2 text-lg font-semibold">
				<Settings class="mr-2 size-4" />
				Installation Options
			</Card.Title>
		</Card.Header>
		<Card.Content>
			<div class="flex flex-col gap-4">
				<div class="flex flex-col gap-2">
					<Label class="mb-1">Install Mode</Label>
					<div class="flex gap-2">
						{#each installModeOptions as option}
							<Button
								variant={appDetails.current_user_only === option.value ? 'default' : 'outline'}
								size="sm"
								onclick={() => handleInstallModeChange(option.value)}
								class="flex items-center gap-2"
							>
								<option.icon class="size-4" />
								{option.label}
							</Button>
						{/each}
					</div>
				</div>

				<div class="flex items-center gap-4">
					<Label for="install-path" class="w-20 text-sm font-medium">Install Path</Label>
					<div class="flex flex-1 gap-2">
						<Input
							id="install-path"
							bind:value={appDetails.install_path}
							placeholder="Select installation directory"
							class={`flex-1 ${pathError ? 'border-destructive' : ''}`}
							oninput={() => (pathError = false)}
						/>
						<Button onclick={selectInstallPath} variant="outline" size="icon" class="shrink-0">
							<FolderOpen class="size-4" />
						</Button>
					</div>
				</div>

				{#if appDetails.install_path && appDetails.info.name}
					<div class="text-muted-foreground text-xs">
						Final path: {formattedAppPath}
					</div>
				{/if}

				<div class="flex flex-col gap-3">
					<Label class="text-sm font-medium">Options</Label>
					<div class="space-y-3 pl-4">
						<div class="flex items-center space-x-2">
							<Checkbox
								id="desktop-shortcut"
								bind:checked={appDetails.config.create_desktop_shortcut}
							/>
							<Label for="desktop-shortcut" class="text-sm font-normal"
								>Create Desktop Shortcut</Label
							>
						</div>
						<div class="flex items-center space-x-2">
							<Checkbox
								id="start-menu"
								bind:checked={appDetails.config.create_start_menu_shortcut}
							/>
							<Label for="start-menu" class="text-sm font-normal">Create Start Menu Shortcut</Label>
						</div>
						<div class="flex items-center space-x-2">
							<Checkbox id="registry-key" bind:checked={appDetails.config.create_registry_key} />
							<Label for="registry-key" class="text-sm font-normal">Create Registry Key</Label>
						</div>
						<div class="flex items-center space-x-2">
							<Checkbox id="add-to-path" bind:checked={appDetails.config.add_to_path} />
							<Label for="add-to-path" class="text-sm font-normal">Add to PATH</Label>
						</div>
					</div>
				</div>
			</div>
		</Card.Content>
	</Card.Root>
</div>
