<script lang="ts">
	import type { LanguageType } from '#/LanguageType';
	import type { ThemeType } from '#/ThemeType';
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
</script>

<div>
	<div>
		<Card.Root>
			<Card.Header>
				<Card.Title>
					<Settings class="mr-2 size-4" />
					Basic Settings
				</Card.Title>
			</Card.Header>
			<Card.Content>
				<div>
					<div>
						<Label for="language">Language</Label>
						<Select.Root
							type="single"
							value={$settings.language}
							onValueChange={(value: string) => {
								$settings.language = value as LanguageType;
								updateSettings();
							}}
						>
							<Select.Trigger id="language"></Select.Trigger>
							<Select.Content>
								{#each languageOptions as option}
									<Select.Item value={option.value}>{option.label}</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
					</div>
					<div>
						<Label for="theme">Theme</Label>
						<Select.Root
							type="single"
							value={$settings.theme}
							onValueChange={(value: string) => {
								$settings.theme = value as ThemeType;
								updateSettings();
							}}
						>
							<Select.Trigger id="theme"></Select.Trigger>
							<Select.Content>
								{#each themeOptions as option}
									<Select.Item value={option.value}>{option.label}</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
					</div>
					<div>
						<Label>Minimize to Tray</Label>
						<Switch
							bind:checked={$settings.minimize_to_tray_on_close}
							onCheckedChange={updateSettings}
						/>
					</div>
					<div>
						<Label>Auto Startup</Label>
						<Switch
							bind:checked={$settings.auto_startup}
							disabled={!$settings.minimize_to_tray_on_close}
							onCheckedChange={updateSettings}
						/>
					</div>
					<div>
						<Label>Context Menu</Label>
						<Switch bind:checked={$settings.context_menu} onCheckedChange={updateSettings} />
					</div>
				</div>
			</Card.Content>
		</Card.Root>

		<Card.Root>
			<Card.Header>
				<Card.Title>
					<MonitorDown class="mr-2 size-4" />
					App Installation
				</Card.Title>
			</Card.Header>
			<Card.Content>
				<div>
					<Label for="install-mode">Default Install Mode</Label>
					<Select.Root
						type="single"
						value={$settings.app_install.current_user_only ? 'true' : 'false'}
						onValueChange={(value: string) => {
							$settings.app_install.current_user_only = value === 'true';
							updateSettings();
						}}
					>
						<Select.Trigger id="install-mode"></Select.Trigger>
						<Select.Content>
							{#each installModeOptions as option}
								<Select.Item value={option.value.toString()}>{option.label}</Select.Item>
							{/each}
						</Select.Content>
					</Select.Root>
				</div>
				<div>
					<Card.Root>
						<Card.Header>
							<Card.Title>
								<User class="mr-2 size-4" />
								Current User
							</Card.Title>
						</Card.Header>
						<Card.Content>
							<div>
								<Label>Desktop Shortcut</Label>
								<Switch
									bind:checked={$settings.app_install.current_user.create_desktop_shortcut}
									onCheckedChange={updateSettings}
								/>
							</div>
							<div>
								<Label>Registry Key</Label>
								<Switch
									bind:checked={$settings.app_install.current_user.create_registry_key}
									onCheckedChange={updateSettings}
								/>
							</div>
							<div>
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
								/>
								<Button
									onclick={() => selectAppInstallPath('current_user')}
									variant="outline"
									size="icon"
								>
									<FolderOpen class="size-4" />
								</Button>
							</div>
						</Card.Content>
					</Card.Root>
					<Card.Root>
						<Card.Header>
							<Card.Title>
								<Users class="mr-2 size-4" />
								All Users
							</Card.Title>
						</Card.Header>
						<Card.Content>
							<div>
								<Label>Desktop Shortcut</Label>
								<Switch
									bind:checked={$settings.app_install.all_users.create_desktop_shortcut}
									onCheckedChange={updateSettings}
								/>
							</div>
							<div>
								<Label>Registry Key</Label>
								<Switch
									bind:checked={$settings.app_install.all_users.create_registry_key}
									onCheckedChange={updateSettings}
								/>
							</div>
							<div>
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
								/>
								<Button
									onclick={() => selectAppInstallPath('all_users')}
									variant="outline"
									size="icon"
								>
									<FolderOpen class="size-4" />
								</Button>
							</div>
						</Card.Content>
					</Card.Root>
				</div>
			</Card.Content>
		</Card.Root>

		<Card.Root>
			<Card.Header>
				<Card.Title>
					<Wrench class="mr-2 size-4" />
					Tool Installation
				</Card.Title>
			</Card.Header>
			<Card.Content>
				<div class="flex items-center gap-2">
					<Input
						bind:value={$settings.tool_install.install_path}
						placeholder="Install Path"
						oninput={updateSettings}
					/>
					<Button onclick={selectToolInstallPath} variant="outline" size="icon">
						<FolderOpen class="size-4" />
					</Button>
				</div>
				<div>
					<Label>Add to PATH</Label>
					<Switch
						bind:checked={$settings.tool_install.add_to_path}
						onCheckedChange={updateSettings}
					/>
				</div>
			</Card.Content>
		</Card.Root>

		<Card.Root>
			<Card.Content>
				<div>AP</div>
				<h1>AppPorter</h1>
				<p>v0.2.0</p>
				<a href="https://github.com/AppPorter/AppPorter" target="_blank">
					<Badge>
						<span>GitHub</span>
					</Badge>
				</a>
			</Card.Content>
		</Card.Root>
	</div>

	{#if isSettingsChanged()}
		<div>
			<Button onclick={reloadApp} variant="outline" size="icon">
				<RotateCcw class="size-4" />
			</Button>
		</div>
	{/if}
</div>
