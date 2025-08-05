<script lang="ts">
	import type { Item } from '#/Item';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog/index.js';
	import { exec } from '$lib/utils/exec';
	import { Check, X } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		item: Item;
	}
	const { item }: Props = $props();
	const { type, content } = item;

	const dispatch = createEventDispatcher<{ loadLibrary: void }>();

	let showDialog = $state(false);

	export function handleStatusClick() {
		if (!content?.installed) {
			return;
		}

		const validation = content.validation_status || {};
		const fileExists = validation?.file_exists;
		const pathExists = validation?.path_exists;

		if (type === 'tool') {
			if (!fileExists || !pathExists) {
				showDialog = true;
			}
		} else {
			const registryValid = 'registry_valid' in validation;
			if (!fileExists || !registryValid || !pathExists) {
				showDialog = true;
			}
		}
	}

	async function handleValidationAction(action: 'reinstall' | 'repair' | 'uninstall') {
		if (!content) return;

		if (action === 'uninstall') {
			// TODO: Handle uninstall through store
			showDialog = false;
		} else if (action === 'reinstall') {
			// TODO: Handle reinstall through store
			showDialog = false;
		} else {
			const commandName = type === 'app' ? 'RepairApp' : 'RepairTool';

			await exec(commandName, {
				id: content.id
			});
			dispatch('loadLibrary');
			showDialog = false;
		}
	}

	function getActionType() {
		if (!content) return 'repair';
		const details = content.details;
		if (type === 'tool') {
			if (details && 'name' in details && !content.validation_status?.file_exists) {
				return 'reinstall';
			}
			return 'repair';
		}
		if (details && 'info' in details && details.info && !content.validation_status?.file_exists) {
			return 'reinstall';
		}
		return 'repair';
	}

	function getName() {
		if (content.details && 'info' in content.details && content.details.info) {
			return content.details.info.name;
		} else if (content.details && 'name' in content.details) {
			return content.details.name;
		}
		return '';
	}
</script>

<Dialog.Root bind:open={showDialog}>
	<Dialog.Content class="max-w-lg">
		<Dialog.Header>
			<Dialog.Title>Validation Error</Dialog.Title>
		</Dialog.Header>
		{#if content}
			<div class="flex flex-col gap-4">
				<div>
					There is an issue with {getName()}
				</div>
				<div class="space-y-2">
					<div class="flex items-center justify-between rounded p-2">
						<span>File Exists</span>
						{#if content.validation_status?.file_exists}
							<Check class="size-4 text-green-500" />
						{:else}
							<X class="size-4 text-red-500" />
						{/if}
					</div>
					{#if type === 'app' && content.details && 'config' in content.details && content.details.config?.create_registry_key}
						<div class="flex items-center justify-between rounded p-2">
							<span>Registry Valid</span>
							{#if 'registry_valid' in content.validation_status}
								<Check class="size-4 text-green-500" />
							{:else}
								<X class="size-4 text-red-500" />
							{/if}
						</div>
					{/if}
					{#if content.details && (('config' in content.details && content.details.config?.add_to_path) || ('add_to_path' in content.details && content.details.add_to_path))}
						<div class="flex items-center justify-between rounded p-2">
							<span>Path Exists</span>
							{#if content.validation_status?.path_exists}
								<Check class="size-4 text-green-500" />
							{:else}
								<X class="size-4 text-red-500" />
							{/if}
						</div>
					{/if}
				</div>
				<div class="flex justify-end gap-2">
					<Button variant="destructive" onclick={() => handleValidationAction('uninstall')}>
						Uninstall
					</Button>
					<Button onclick={() => handleValidationAction(getActionType())}>
						{getActionType() === 'reinstall' ? 'Reinstall' : 'Repair'}
					</Button>
				</div>
			</div>
		{/if}
	</Dialog.Content>
</Dialog.Root>
