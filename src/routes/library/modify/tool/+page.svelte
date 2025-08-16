<script lang="ts">
	import type { Tool } from '#/Tool';
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import * as Card from '$lib/components/ui/card/index.js';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Switch } from '$lib/components/ui/switch';
	import { modifyConfig } from '$lib/stores/modify_config';
	import { exec } from '$lib/utils/exec';
	import { FolderOpen, Settings, Wrench } from '@lucide/svelte';
	import { open } from '@tauri-apps/plugin-dialog';
	import { getContext, onMount } from 'svelte';

	const setProps =
		getContext<(props: { handleModifyClick: () => void; isLoading?: boolean }) => void>('setProps');

	let tool = $state<Tool>({} as Tool);
	let isLoading = $state(true);

	let pathError = $state(false);
	let nameError = $state(false);

	let name = $state('');
	let addToPath = $state<string | null>(null);
	let parentInstallPath = $state('');

	onMount(async () => {
		if (!$modifyConfig.active || $modifyConfig.item.type !== 'tool') {
			goto('/library');
			return;
		}

		tool = $modifyConfig.item.content;

		name = tool.details.info.name;
		addToPath = tool.details.config.add_to_path;
		parentInstallPath = tool.details.path.install_path.replace(/\\[^\\]+$/, '');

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

	async function handleModifyClick() {
		pathError = false;
		nameError = false;
		nameError = !name;
		pathError = !parentInstallPath;

		let installPath = '';
		if (!pathError) {
			try {
				const validatedPath = await exec<string>('ValidatePath', {
					path: parentInstallPath
				});
				parentInstallPath = validatedPath;
				installPath = `${parentInstallPath}\\${name}`;
			} catch (error) {
				console.error('Path validation error:', error);
				pathError = true;
			}
		}

		if (nameError || pathError) {
			return;
		}

		try {
			const newTool: Tool = {
				id: tool.id,
				timestamp_add: tool.timestamp_add,
				timestamp_update: new Date().toISOString(),
				installed: true,
				url: tool.url,
				archive_password: tool.archive_password,
				details: {
					info: {
						name
					},
					config: {
						add_to_path: addToPath
					},
					path: {
						install_path: installPath
					}
				},
				validation_status: tool.validation_status,
				update_status: tool.update_status
			};

			await exec('ModifyTool', { new_tool: newTool, id: tool.id });
			modifyConfig.reset();
			goto('/library');
		} catch (error) {
			console.error('Modify tool error:', error);
		}
	}

	const formattedToolPath = $derived(() => {
		if (!parentInstallPath || !name) return '';
		return `${parentInstallPath}\\${name}`;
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
				Modify tool: <span class="font-medium">{tool.details?.info.name || 'Loading...'}</span>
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
						<p class="text-muted-foreground text-sm">Loading tool details...</p>
					</div>
				</div>
			{/if}
			<div class="flex flex-col gap-4">
				<div class="flex items-center gap-4">
					<Label for="tool-name" class="w-20">Name</Label>
					<Input
						id="tool-name"
						bind:value={name}
						placeholder="Tool Name"
						class={`flex-1 ${nameError ? 'border-destructive' : ''}`}
					/>
				</div>
				<div class="flex items-center gap-4">
					<Label for="tool-path" class="w-20">Install Path</Label>
					<div class="flex flex-1 gap-2">
						<Input
							id="tool-path"
							bind:value={parentInstallPath}
							placeholder="Install Path"
							class={`flex-1 ${pathError ? 'border-destructive' : ''}`}
						/>
						<Button variant="outline" size="icon" onclick={selectInstallPath}>
							<FolderOpen class="size-4" />
						</Button>
					</div>
				</div>
				{#if formattedToolPath()}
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
		</Card.Content>
	</Card.Root>
</div>
