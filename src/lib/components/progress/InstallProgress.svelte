<script lang="ts">
	import { goto } from '$app/navigation';
	import Progress from '$lib/components/progress/Progress.svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import * as Drawer from '$lib/components/ui/drawer/index.js';
	import { installConfig } from '$lib/stores/install_config';
	import { exec } from '$lib/utils/exec';
	import {
		installApp,
		type AppInstallProgress,
		type AppInstallResult
	} from '$lib/utils/install_app';
	import {
		installTool,
		type ToolInstallProgress,
		type ToolInstallResult
	} from '$lib/utils/install_tool';
	import { Archive, CheckCircle, Folder, Home, Image, Play, X } from '@lucide/svelte';

	interface Props {
		open: boolean;
		type: 'app' | 'tool';
	}

	let { open = $bindable(false), type }: Props = $props();

	let progress = $state<AppInstallProgress | ToolInstallProgress>({
		mode: 'indeterminate',
		value: 0,
		status: '',
		isFinished: false,
		canClose: false
	});

	let installResult = $state<AppInstallResult | ToolInstallResult | null>(null);
	let error = $state<string | null>(null);
	let executablePathCopied = $state(false);
	let installPathCopied = $state(false);

	$effect(() => {
		if (open) {
			handleInstall();
		} else {
			progress = {
				mode: 'indeterminate',
				value: 0,
				status: '',
				isFinished: false,
				canClose: false
			};
			installResult = null;
			error = null;
		}
	});

	async function handleInstall() {
		try {
			error = null;

			if (type === 'app') {
				const result = await installApp((p) => {
					progress = p;
				});
				installResult = result;
			} else {
				const result = await installTool((p) => {
					progress = p;
				});
				installResult = result;
			}
		} catch (e) {
			error = e as string;
			progress = {
				...progress,
				status: 'Installation failed',
				canClose: true
			};
		}
	}

	async function handleOpenExecutable() {
		if (type === 'app' && installResult && 'fullPath' in installResult && installResult.fullPath) {
			await exec('OpenApp', {
				path: installResult.fullPath
			});
		}
	}

	async function handleOpenInstallFolder() {
		if (installResult) {
			await exec('OpenFolder', {
				path: installResult.installPath
			});
		}
	}

	async function handleCopy(text: string, type: 'executable' | 'install') {
		await navigator.clipboard.writeText(text);
		if (type === 'executable') {
			executablePathCopied = true;
			setTimeout(() => {
				executablePathCopied = false;
			}, 2000);
		} else {
			installPathCopied = true;
			setTimeout(() => {
				installPathCopied = false;
			}, 2000);
		}
	}

	function handleClose() {
		open = false;
		goto('/install/home');
	}

	const isApp = $derived(type === 'app');
	const config = $derived(isApp ? $installConfig.app_details : $installConfig.tool_details);
	const iconOrDefault = $derived(isApp ? $installConfig.app_details.info.icon : null);
	const nameOrDefault = $derived(
		isApp
			? $installConfig.app_details.info.name
			: $installConfig.tool_details.name || 'Extracted Files'
	);
	const versionOrDefault = $derived(
		isApp ? $installConfig.app_details.info.version || 'Version N/A' : 'Tool extraction'
	);
	const publisherOrDefault = $derived(
		isApp ? $installConfig.app_details.info.publisher || 'Publisher N/A' : ''
	);
</script>

<Drawer.Root bind:open>
	<Drawer.Content class="h-full">
		<div class="flex h-[95%] flex-col">
			<Drawer.Header>
				<Drawer.Title class="flex items-center gap-2">
					<span class={progress.isFinished ? 'text-green-600' : 'text-primary-600'}>
						{#if progress.isFinished}
							<CheckCircle class="size-5" />
						{:else if isApp}
							<Play class="size-5" />
						{:else}
							<Archive class="size-5" />
						{/if}
					</span>
					{isApp ? 'Installing App' : 'Extracting Tool'}
				</Drawer.Title>
				<Drawer.Description>
					{isApp
						? 'Installing application with configurations'
						: 'Extracting files and configuring environment'}
				</Drawer.Description>
			</Drawer.Header>

			<div class="flex-1 overflow-auto px-4">
				<Card.Root class="shadow-sm">
					<Card.Content class="p-4">
						<div class="space-y-4">
							<div class="flex items-center gap-3">
								<div
									class="bg-surface-50 dark:bg-surface-800 flex size-10 shrink-0 items-center justify-center overflow-hidden rounded-lg"
								>
									{#if iconOrDefault}
										<img src={iconOrDefault} class="size-8 object-contain" alt="App Icon" />
									{:else if isApp}
										<Image class="text-muted-foreground size-6" />
									{:else}
										<Archive class="text-muted-foreground size-6" />
									{/if}
								</div>
								<div class="min-w-0 flex-1">
									<h3 class="text-base leading-none font-medium">
										{nameOrDefault}
									</h3>
									<p class="text-muted-foreground mt-1 text-xs">
										{versionOrDefault}
									</p>
									{#if publisherOrDefault}
										<p class="text-muted-foreground mt-0.5 text-xs">
											{publisherOrDefault}
										</p>
									{/if}
								</div>
							</div>

							<Progress mode={progress.mode} value={progress.value} status={progress.status} />

							{#if installResult}
								<div class="space-y-2">
									<div class="flex items-center justify-between">
										<div class="flex items-center gap-2">
											<Folder class="size-4" />
											<span class="text-sm font-medium">Install Path</span>
										</div>
										<Button
											variant="outline"
											size="sm"
											class="h-7 w-8 p-0"
											onclick={() => handleCopy(installResult!.installPath, 'install')}
										>
											{#if installPathCopied}
												<CheckCircle class="size-3 text-green-600" />
											{:else}
												<span class="text-xs">📋</span>
											{/if}
										</Button>
									</div>
									<p class="bg-muted rounded p-2 text-sm font-medium break-all select-text">
										{installResult.installPath}
									</p>
								</div>
							{/if}

							{#if isApp && installResult && 'fullPath' in installResult && installResult.fullPath}
								<div class="space-y-2">
									<div class="flex items-center justify-between">
										<div class="flex items-center gap-2">
											<Play class="size-4" />
											<span class="text-sm font-medium">Executable Path</span>
										</div>
										<Button
											variant="outline"
											size="sm"
											class="h-7 w-8 p-0"
											onclick={() =>
												handleCopy((installResult as AppInstallResult).fullPath, 'executable')}
										>
											{#if executablePathCopied}
												<CheckCircle class="size-3 text-green-600" />
											{:else}
												<span class="text-xs">📋</span>
											{/if}
										</Button>
									</div>
									<p class="bg-muted rounded p-2 text-sm font-medium break-all select-text">
										{(installResult as AppInstallResult).fullPath}
									</p>
								</div>
							{/if}

							{#if error}
								<div class="border-destructive bg-destructive/10 rounded-md border p-3">
									<p class="text-destructive text-sm">{error}</p>
								</div>
							{/if}
						</div>
					</Card.Content>
				</Card.Root>
			</div>

			<div class="flex items-center justify-between px-4 py-3">
				<div class="flex items-center gap-2">
					{#if progress.isFinished && !error}
						{#if isApp && installResult && 'fullPath' in installResult && installResult.fullPath}
							<Button variant="outline" size="sm" onclick={handleOpenExecutable}>
								<Play class="mr-2 size-4" />
								Open
							</Button>
						{/if}
						<Button variant="outline" size="sm" onclick={handleOpenInstallFolder}>
							<Folder class="mr-2 size-4" />
							Open Folder
						</Button>
					{/if}
				</div>

				<Button
					disabled={!progress.canClose}
					variant={progress.isFinished && !error ? 'default' : 'destructive'}
					size="sm"
					class="w-24"
					onclick={handleClose}
				>
					{#if progress.isFinished && !error}
						<Home class="mr-2 size-4" />
						Finish
					{:else}
						<X class="mr-2 size-4" />
						Close
					{/if}
				</Button>
			</div>
		</div>
	</Drawer.Content>
</Drawer.Root>
