<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Drawer from '$lib/components/ui/drawer/index.js';
	import { HardDrive } from '@lucide/svelte';
	import { invoke } from '@tauri-apps/api/core';
	import type { Disk } from '../../../src-tauri/bindings/Disk';

	interface Props {
		open: boolean;
		currentLibrary?: string;
		onSelect: (libraryPath: string) => void;
	}

	let { open = $bindable(false), currentLibrary, onSelect }: Props = $props();

	let disks = $state<Disk[]>([]);
	let selectedDisk = $state<Disk | null>(null);
	let loading = $state(false);

	async function loadDisks() {
		try {
			loading = true;
			const result = await invoke('exec', {
				cmd: { name: 'GetDisks' }
			});
			disks = JSON.parse(result as string);
		} catch (error) {
			console.error('Failed to load disks:', error);
		} finally {
			loading = false;
		}
	}

	function handleSelect() {
		if (selectedDisk) {
			const libraryPath = formatLibraryPath(selectedDisk.mount_point.toString());
			onSelect(libraryPath);
		}
		open = false;
	}

	function handleCancel() {
		selectedDisk = null;
		open = false;
	}

	function formatSize(bytes: bigint): string {
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		let size = Number(bytes);
		let unitIndex = 0;

		while (size >= 1024 && unitIndex < units.length - 1) {
			size /= 1024;
			unitIndex++;
		}

		return `${size.toFixed(1)} ${units[unitIndex]}`;
	}

	function formatLibraryPath(mountPoint: string): string {
		return mountPoint.endsWith('\\')
			? `${mountPoint}PackPorter-Library`
			: `${mountPoint}\\PackPorter-Library`;
	}

	function findDiskByLibraryPath(libraryPath: string): Disk | null {
		if (!libraryPath) return null;

		return (
			disks.find((disk) => {
				const expectedPath = formatLibraryPath(disk.mount_point);
				return expectedPath === libraryPath;
			}) || null
		);
	}

	$effect(() => {
		if (open) {
			loadDisks();
		}
	});

	$effect(() => {
		if (disks.length > 0 && currentLibrary && !selectedDisk) {
			selectedDisk = findDiskByLibraryPath(currentLibrary);
		}
	});

	$effect(() => {
		if (!open) {
			selectedDisk = null;
		}
	});
</script>

<Drawer.Root bind:open>
	<Drawer.Content class="h-full">
		<div class="flex h-[95%] flex-col">
			<Drawer.Header>
				<Drawer.Title class="flex items-center gap-2">
					<HardDrive class="size-4" />
					Select Disk
				</Drawer.Title>
				<Drawer.Description>Choose a disk for installation</Drawer.Description>
			</Drawer.Header>

			<div class="flex-1 overflow-y-auto px-4">
				{#if loading}
					<div class="flex h-full items-center justify-center">
						<div class="text-muted-foreground">Loading disks...</div>
					</div>
				{:else if disks.length === 0}
					<div class="flex h-full items-center justify-center">
						<div class="text-muted-foreground">No disks found</div>
					</div>
				{:else}
					<div class="space-y-2 pb-4">
						{#each disks as disk}
							<button
								class="hover:bg-muted w-full rounded-lg border p-4 text-left transition-colors {selectedDisk ===
								disk
									? 'border-primary bg-muted'
									: 'border-border'}"
								onclick={() => (selectedDisk = disk)}
							>
								<div class="flex items-center gap-3">
									<HardDrive class="text-muted-foreground size-5" />
									<div class="flex-1">
										<div class="flex items-center gap-2">
											<span class="font-medium">{formatLibraryPath(disk.mount_point)}</span>
											{#if disk.removable}
												<span
													class="rounded bg-orange-100 px-2 py-0.5 text-xs text-orange-800 dark:bg-orange-900 dark:text-orange-200"
												>
													Removable
												</span>
											{/if}
										</div>
										<div class="text-muted-foreground mt-1 text-sm">
											{disk.file_system} • {disk.disk_type}
										</div>
										<div class="text-muted-foreground mt-1 text-sm">
											{formatSize(disk.available_space)} free of {formatSize(disk.total_space)}
										</div>
									</div>
								</div>
							</button>
						{/each}
					</div>
				{/if}
			</div>

			<div class="p-4">
				<div class="flex justify-between gap-2">
					<Button variant="outline" onclick={handleCancel}>Cancel</Button>
					<Button disabled={!selectedDisk} onclick={handleSelect}>Select</Button>
				</div>
			</div>
		</div>
	</Drawer.Content>
</Drawer.Root>
