<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog/index.js';
	import type { ItemTypes } from '$lib/stores/library';
	import { exec } from '$lib/utils/exec';
	import { Check, X } from '@lucide/svelte';
	import { createEventDispatcher } from 'svelte';

	interface Props {
		item: {
			id: string;
			type: ItemTypes;
			installed?: boolean;
			details?: {
				info?: { name: string };
				name?: string;
				config?: {
					create_registry_key?: boolean;
					add_to_path?: boolean;
				};
				add_to_path?: boolean;
			};
			validation_status?: {
				file_exists?: boolean;
				registry_valid?: boolean;
				path_exists?: boolean;
			};
		};
	}

	const dispatch = createEventDispatcher<{ loadLibrary: void }>();

	let appToValidate: Props['item'] | null = $state(null);
	let showDialog = $state(false);

	export function handleStatusClick(appData: Props['item']) {
		if (!appData?.installed) {
			return;
		}

		appToValidate = appData;

		const validation = appData.validation_status || {};
		const fileExists = validation?.file_exists;
		const pathExists = validation?.path_exists;

		if (appData.type === 'tool') {
			if (!fileExists || !pathExists) {
				showDialog = true;
			}
		} else {
			const registryValid = validation?.registry_valid;
			if (!fileExists || !registryValid || !pathExists) {
				showDialog = true;
			}
		}
	}

	async function handleValidationAction(action: 'reinstall' | 'repair' | 'uninstall') {
		if (!appToValidate) return;

		if (action === 'uninstall') {
			// TODO: Handle uninstall through store
			showDialog = false;
		} else if (action === 'reinstall') {
			// TODO: Handle reinstall through store
			showDialog = false;
		} else {
			const commandName = appToValidate.type === 'app' ? 'RepairApp' : 'RepairTool';

			await exec(commandName, {
				id: appToValidate.id
			});
			dispatch('loadLibrary');
			showDialog = false;
		}
	}

	function getActionType() {
		if (!appToValidate) return 'repair';
		const details = appToValidate.details;
		if (appToValidate.type === 'tool') {
			if (details && 'name' in details && !appToValidate.validation_status?.file_exists) {
				return 'reinstall';
			}
			return 'repair';
		}
		if (
			details &&
			'info' in details &&
			details.info &&
			!appToValidate.validation_status?.file_exists
		) {
			return 'reinstall';
		}
		return 'repair';
	}

	function getName(item: Props['item']) {
		if (item.details && 'info' in item.details && item.details.info) {
			return item.details.info.name;
		} else if (item.details && 'name' in item.details) {
			return item.details.name;
		}
		return '';
	}
</script>

<Dialog.Root bind:open={showDialog}>
	<Dialog.Content class="max-w-lg">
		<Dialog.Header>
			<Dialog.Title>Validation Error</Dialog.Title>
		</Dialog.Header>
		{#if appToValidate}
			<div class="flex flex-col gap-4">
				<div>
					There is an issue with {getName(appToValidate)}
				</div>
				<div class="space-y-2">
					<div class="flex items-center justify-between rounded p-2">
						<span>File Exists</span>
						{#if appToValidate.validation_status?.file_exists}
							<Check class="size-4 text-green-500" />
						{:else}
							<X class="size-4 text-red-500" />
						{/if}
					</div>
					{#if appToValidate.type === 'app' && appToValidate.details && 'config' in appToValidate.details && appToValidate.details.config?.create_registry_key}
						<div class="flex items-center justify-between rounded p-2">
							<span>Registry Valid</span>
							{#if appToValidate.validation_status?.registry_valid}
								<Check class="size-4 text-green-500" />
							{:else}
								<X class="size-4 text-red-500" />
							{/if}
						</div>
					{/if}
					{#if appToValidate.details && (('config' in appToValidate.details && appToValidate.details.config?.add_to_path) || ('add_to_path' in appToValidate.details && appToValidate.details.add_to_path))}
						<div class="flex items-center justify-between rounded p-2">
							<span>Path Exists</span>
							{#if appToValidate.validation_status?.path_exists}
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
