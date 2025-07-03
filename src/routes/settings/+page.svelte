<script lang="ts">
	import { Badge } from '$lib/components/ui/badge';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import * as Select from '$lib/components/ui/select/index.js';
	import { Switch } from '$lib/components/ui/switch';
	import { settings } from '$lib/stores/settings';
	import { exec } from '$lib/utils/exec';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import MonitorDown from '@lucide/svelte/icons/monitor-down';
	import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
	import Settings from '@lucide/svelte/icons/settings';
	import User from '@lucide/svelte/icons/user';
	import Users from '@lucide/svelte/icons/users';
	import Wrench from '@lucide/svelte/icons/wrench';
	import { open } from '@tauri-apps/plugin-dialog';
	import { onMount } from 'svelte';

	let initialSettings: typeof $settings | null = $state(null);

	const isSettingsChanged = $derived(() => {
		if (!initialSettings) return false;
		return JSON.stringify($settings) !== JSON.stringify(initialSettings);
	});

	const languageOptions = [
		{ label: 'English', value: 'en' },
		{ label: '简体中文', value: 'zh-hans' },
		{ label: '繁体中文', value: 'zh-hant' },
		{ label: 'Français', value: 'fr' },
		{ label: 'Deutsch', value: 'de' },
		{ label: 'Español', value: 'es' },
		{ label: '日本語', value: 'ja' },
		{ label: '한국어', value: 'ko' },
		{ label: 'Русский', value: 'ru' }
	];

	const themeOptions = [
		{ label: 'System', value: 'system' },
		{ label: 'Light', value: 'light' },
		{ label: 'Dark', value: 'dark' }
	];

	const installModeOptions = [
		{ label: 'Current User', value: true },
		{ label: 'All Users', value: false }
	];

	onMount(async () => {
		await settings.loadSettings();
		initialSettings = $settings;
	});

	$effect(() => {
		if (isSettingsChanged()) {
			settings.saveSettings();
		}
	});

	function reloadApp() {
		window.location.reload();
	}

	async function selectAppInstallPath(userType: 'current_user' | 'all_users') {
		const selected = (await open({
			directory: true
		})) as string;

		if (selected) {
			if (userType === 'current_user') {
				$settings.app_install.current_user.install_path = selected;
			} else {
				$settings.app_install.all_users.install_path = selected;
			}
			settings.set($settings);
		}
	}

	async function selectToolInstallPath() {
		const selected = (await open({
			directory: true
		})) as string;
		if (selected) {
			$settings.tool_install.install_path = selected;
			settings.set($settings);
		}
	}

	$effect(() => {
		if (initialSettings && $settings.context_menu !== initialSettings.context_menu) {
			if ($settings.context_menu) {
				exec('RegisterContextMenu');
			} else {
				exec('UnregisterContextMenu');
			}
		}
	});

	$effect(() => {
		if (initialSettings && $settings.auto_startup !== initialSettings.auto_startup) {
			if ($settings.auto_startup) {
				exec('SetStartup');
			} else {
				exec('RemoveStartup');
			}
		}
	});

	function updateSettings() {
		settings.set($settings);
	}

	const languageTriggerContent = $derived(
		languageOptions.find((o) => o.value === $settings.language)?.label ?? 'Select language'
	);
	const themeTriggerContent = $derived(
		themeOptions.find((o) => o.value === $settings.theme)?.label ?? 'Select theme'
	);
	const installModeTriggerContent = $derived(
		installModeOptions.find((o) => o.value === $settings.app_install.current_user_only)?.label ??
			'Select mode'
	);

	let installModeValue = $state($settings.app_install.current_user_only ? 'true' : 'false');
	$effect(() => {
		if (installModeValue !== ($settings.app_install.current_user_only ? 'true' : 'false')) {
			$settings.app_install.current_user_only = installModeValue === 'true';
			updateSettings();
		}
	});
	$effect(() => {
		const v = $settings.app_install.current_user_only ? 'true' : 'false';
		if (installModeValue !== v) installModeValue = v;
	});
</script>

<div class="mx-auto flex max-w-5xl flex-col gap-8 p-6">
	<div class="flex flex-col gap-8">
		<Card.Root class="shadow-md">
			<Card.Header>
				<Card.Title class="flex items-center gap-2 text-lg font-semibold">
					<Settings class="mr-2 size-4" />
					Basic Settings
				</Card.Title>
			</Card.Header>
			<Card.Content>
				<div class="flex flex-col gap-6">
					<div class="flex flex-col gap-2">
						<Label for="language" class="mb-1">Language</Label>
						<Select.Root type="single" name="language" bind:value={$settings.language}>
							<Select.Trigger id="language" class="w-full">
								{languageTriggerContent}
							</Select.Trigger>
							<Select.Content>
								{#each languageOptions as option}
									<Select.Item value={option.value} label={option.label}>
										{option.label}
									</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
					</div>
					<div class="flex flex-col gap-2">
						<Label for="theme" class="mb-1">Theme</Label>
						<Select.Root type="single" name="theme" bind:value={$settings.theme}>
							<Select.Trigger id="theme" class="w-full">
								{themeTriggerContent}
							</Select.Trigger>
							<Select.Content>
								{#each themeOptions as option}
									<Select.Item value={option.value} label={option.label}>
										{option.label}
									</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
					</div>
					<div class="flex items-center justify-between">
						<Label>Minimize to Tray</Label>
						<Switch
							bind:checked={$settings.minimize_to_tray_on_close}
							onCheckedChange={updateSettings}
						/>
					</div>
					<div class="flex items-center justify-between">
						<Label>Auto Startup</Label>
						<Switch
							bind:checked={$settings.auto_startup}
							disabled={!$settings.minimize_to_tray_on_close}
							onCheckedChange={updateSettings}
						/>
					</div>
					<div class="flex items-center justify-between">
						<Label>Context Menu</Label>
						<Switch bind:checked={$settings.context_menu} onCheckedChange={updateSettings} />
					</div>
				</div>
			</Card.Content>
		</Card.Root>

		<Card.Root class="shadow-md">
			<Card.Header>
				<Card.Title class="flex items-center gap-2 text-lg font-semibold">
					<MonitorDown class="mr-2 size-4" />
					App Installation
				</Card.Title>
			</Card.Header>
			<Card.Content>
				<div class="flex flex-col gap-6">
					<div class="flex flex-col gap-2">
						<Label for="install-mode" class="mb-1">Default Install Mode</Label>
						<Select.Root type="single" name="installMode" bind:value={installModeValue}>
							<Select.Trigger id="install-mode" class="w-full">
								{installModeTriggerContent}
							</Select.Trigger>
							<Select.Content>
								{#each installModeOptions as option}
									<Select.Item value={option.value.toString()} label={option.label}>
										{option.label}
									</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
					</div>
					<div class="flex flex-col gap-6 md:flex-row">
						<Card.Root class="flex-1 shadow-sm">
							<Card.Header>
								<Card.Title class="flex items-center gap-2 font-medium">
									<User class="mr-2 size-4" />
									Current User
								</Card.Title>
							</Card.Header>
							<Card.Content>
								<div class="flex flex-col gap-3">
									<div class="flex items-center justify-between">
										<Label>Desktop Shortcut</Label>
										<Switch
											bind:checked={$settings.app_install.current_user.create_desktop_shortcut}
											onCheckedChange={updateSettings}
										/>
									</div>
									<div class="flex items-center justify-between">
										<Label>Registry Key</Label>
										<Switch
											bind:checked={$settings.app_install.current_user.create_registry_key}
											onCheckedChange={updateSettings}
										/>
									</div>
									<div class="flex items-center justify-between">
										<Label>Start Menu Shortcut</Label>
										<Switch
											bind:checked={$settings.app_install.current_user.create_start_menu_shortcut}
											onCheckedChange={updateSettings}
										/>
									</div>
									<div class="flex items-center gap-2">
										<Input
											bind:value={$settings.app_install.current_user.install_path}
											placeholder="Install Path"
											oninput={updateSettings}
											class="flex-1"
										/>
										<Button
											onclick={() => selectAppInstallPath('current_user')}
											variant="outline"
											size="icon"
											class="shrink-0"
										>
											<FolderOpen class="size-4" />
										</Button>
									</div>
								</div>
							</Card.Content>
						</Card.Root>
						<Card.Root class="flex-1 shadow-sm">
							<Card.Header>
								<Card.Title class="flex items-center gap-2 font-medium">
									<Users class="mr-2 size-4" />
									All Users
								</Card.Title>
							</Card.Header>
							<Card.Content>
								<div class="flex flex-col gap-3">
									<div class="flex items-center justify-between">
										<Label>Desktop Shortcut</Label>
										<Switch
											bind:checked={$settings.app_install.all_users.create_desktop_shortcut}
											onCheckedChange={updateSettings}
										/>
									</div>
									<div class="flex items-center justify-between">
										<Label>Registry Key</Label>
										<Switch
											bind:checked={$settings.app_install.all_users.create_registry_key}
											onCheckedChange={updateSettings}
										/>
									</div>
									<div class="flex items-center justify-between">
										<Label>Start Menu Shortcut</Label>
										<Switch
											bind:checked={$settings.app_install.all_users.create_start_menu_shortcut}
											onCheckedChange={updateSettings}
										/>
									</div>
									<div class="flex items-center gap-2">
										<Input
											bind:value={$settings.app_install.all_users.install_path}
											placeholder="Install Path"
											oninput={updateSettings}
											class="flex-1"
										/>
										<Button
											onclick={() => selectAppInstallPath('all_users')}
											variant="outline"
											size="icon"
											class="shrink-0"
										>
											<FolderOpen class="size-4" />
										</Button>
									</div>
								</div>
							</Card.Content>
						</Card.Root>
					</div>
				</div>
			</Card.Content>
		</Card.Root>

		<Card.Root class="shadow-md">
			<Card.Header>
				<Card.Title class="flex items-center gap-2 text-lg font-semibold">
					<Wrench class="mr-2 size-4" />
					Tool Installation
				</Card.Title>
			</Card.Header>
			<Card.Content>
				<div class="flex flex-col gap-4">
					<div class="flex items-center gap-2">
						<Input
							bind:value={$settings.tool_install.install_path}
							placeholder="Install Path"
							oninput={updateSettings}
							class="flex-1"
						/>
						<Button onclick={selectToolInstallPath} variant="outline" size="icon" class="shrink-0">
							<FolderOpen class="size-4" />
						</Button>
					</div>
					<div class="flex items-center justify-between">
						<Label>Add to PATH</Label>
						<Switch
							bind:checked={$settings.tool_install.add_to_path}
							onCheckedChange={updateSettings}
						/>
					</div>
				</div>
			</Card.Content>
		</Card.Root>

		<Card.Root class="border-muted mt-4 border shadow-none">
			<Card.Content>
				<div class="flex flex-col items-center gap-2 py-4">
					<div class="text-2xl font-bold tracking-tight">AP</div>
					<h1 class="text-xl font-semibold">AppPorter</h1>
					<p class="text-muted-foreground">v0.2.0</p>
					<a href="https://github.com/AppPorter/AppPorter" target="_blank">
						<Badge class="px-3 py-1 text-base">
							<span>GitHub</span>
						</Badge>
					</a>
				</div>
			</Card.Content>
		</Card.Root>
	</div>

	{#if isSettingsChanged()}
		<div class="fixed right-8 bottom-8 z-50">
			<Button onclick={reloadApp} variant="outline" size="icon" class="shadow-lg">
				<RotateCcw class="size-4" />
				<span class="sr-only">Reload</span>
			</Button>
		</div>
	{/if}
</div>
