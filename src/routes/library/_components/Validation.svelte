<script lang="ts">
	import type { Item } from '#/Item';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog/index.js';
	import { exec } from '$lib/utils/exec';
	import { Check, X } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		item: Item;
		open: boolean;
	}
	const { item, open = $bindable(false) }: Props = $props();
	const { type, content } = item;

	const dispatch = createEventDispatcher<{ loadLibrary: void }>();

	let showDialog = $state(false);

	async function handleValidationAction(action: 'reinstall' | 'repair' | 'uninstall') {
		switch (action) {
			case 'uninstall':
				// TODO: Handle uninstall through store
				break;
			case 'reinstall':
				// TODO: Handle reinstall through store
				break;
			case 'repair':
				const commandName = type === 'app' ? 'RepairApp' : 'RepairTool';

				await exec(commandName, {
					id: content.id
				});
				dispatch('loadLibrary');
		}
		showDialog = false;
	}

	function getActionType() {
		if (!content.validation_status.file_exists) {
			return 'reinstall';
		}
		return 'repair';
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
					There is an issue with {content.details.info.name}
				</div>
				<div class="space-y-2">
					<div class="flex items-center justify-between rounded p-2">
						<span>File Exists</span>
						{#if content.validation_status.file_exists}
							<Check class="size-4 text-green-500" />
						{:else}
							<X class="size-4 text-red-500" />
						{/if}
					</div>
					{#if type === 'app' && content.details.config.create_registry_key}
						<div class="flex items-center justify-between rounded p-2">
							<span>Registry Valid</span>
							{#if content.validation_status.registry_valid}
								<Check class="size-4 text-green-500" />
							{:else}
								<X class="size-4 text-red-500" />
							{/if}
						</div>
					{/if}
					{#if content.details.config.add_to_path}
						<div class="flex items-center justify-between rounded p-2">
							<span>Path Exists</span>
							{#if content.validation_status.path_exists}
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
