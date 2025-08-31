<script lang="ts">
	import type { InstallConfig } from '#/InstallConfig';
	import { goto } from '$app/navigation';
	import Progress from '$lib/components/progress/Progress.svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import * as Drawer from '$lib/components/ui/drawer/index.js';
	import { exec } from '$lib/utils/exec';
	import { install, type InstallProgress, type InstallResult } from '$lib/utils/install';
	import { Archive, CheckCircle, Copy, Folder, Home, Image, Play, X } from '@lucide/svelte';

	interface Props {
		installConfig: InstallConfig;
		open: boolean;
	}

	let { installConfig, open = $bindable(false) }: Props = $props();

	let progress = $state<InstallProgress>({
		mode: 'indeterminate',
		value: 0,
		status: '',
		isFinished: false,
		canClose: false
	});

	let installResult = $state<InstallResult | null>(null);
	let executablePathCopied = $state(false);
	let installPathCopied = $state(false);

	let hasExe = $derived(() => installConfig.archive_exe_path !== null);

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
		}
	});

	async function handleInstall() {
		const result = await install(installConfig, (p) => {
			progress = p;
		});
		installResult = result;
	}

	async function handleOpenExecutable() {
		if (hasExe() && installResult && 'fullPath' in installResult && installResult.fullPath) {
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
</script>

<Drawer.Root {open}>
	<Drawer.Content class="h-full">
		<div class="flex h-[95%] flex-col">
			<Drawer.Header>
				<Drawer.Title class="flex items-center gap-2">
					<span class={progress.isFinished ? 'text-green-600' : 'text-primary-600'}>
						{#if progress.isFinished}
							<CheckCircle class="size-5" />
						{:else if hasExe()}
							<Play class="size-5" />
						{:else}
							<Archive class="size-5" />
						{/if}
					</span>
					{hasExe() ? 'Installing App' : 'Extracting Tool'}
				</Drawer.Title>
				<Drawer.Description>
					{hasExe()
						? 'Installing application with configurations'
						: 'Extracting files and configuring environment'}
				</Drawer.Description>
			</Drawer.Header>

			<div class="flex-1 overflow-auto px-4">
				<Card.Root>
					<Card.Content class="p-4">
						<div class="space-y-4">
							<div class="flex items-center gap-3">
								<div
									class="bg-muted flex size-10 shrink-0 items-center justify-center overflow-hidden rounded-lg border"
								>
									{#if installConfig.info.icon}
										<img
											src={installConfig.info.icon}
											class="size-8 object-contain"
											alt="App Icon"
										/>
									{:else if hasExe()}
										<Image class="text-muted-foreground size-6" />
									{:else}
										<Archive class="text-muted-foreground size-6" />
									{/if}
								</div>
								<div class="min-w-0 flex-1">
									<h3 class="text-base leading-none font-medium">
										{installConfig.info.name}
									</h3>
									<p class="text-muted-foreground mt-1 text-xs">
										{installConfig.info.version}
									</p>
									{#if installConfig.info.publisher}
										<p class="text-muted-foreground mt-0.5 text-xs">
											{installConfig.info.publisher}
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
												<Copy class="size-3" />
											{/if}
										</Button>
									</div>
									<p class="bg-muted rounded p-2 text-sm font-medium break-all select-text">
										{installResult.installPath}
									</p>
								</div>
							{/if}

							{#if hasExe() && installResult && 'fullPath' in installResult && installResult.fullPath}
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
												handleCopy((installResult as InstallResult).fullPath, 'executable')}
										>
											{#if executablePathCopied}
												<CheckCircle class="size-3 text-green-600" />
											{:else}
												<Copy class="size-3" />
											{/if}
										</Button>
									</div>
									<p class="bg-muted rounded p-2 text-sm font-medium break-all select-text">
										{(installResult as InstallResult).fullPath}
									</p>
								</div>
							{/if}
						</div>
					</Card.Content>
				</Card.Root>
			</div>

			<div class="flex items-center justify-between px-4 py-3">
				<div class="flex items-center gap-2">
					{#if progress.isFinished}
						{#if hasExe() && installResult && 'fullPath' in installResult && installResult.fullPath}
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
					variant={progress.isFinished ? 'default' : 'destructive'}
					size="sm"
					class="w-24"
					onclick={handleClose}
				>
					{#if progress.isFinished}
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
