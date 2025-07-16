<script lang="ts">
	import ArchiveSelect from '$lib/components/archive-select.svelte';
	import { installConfig } from '$lib/stores/install_config';
	import AppWindow from '@lucide/svelte/icons/app-window';
	import FileTerminal from '@lucide/svelte/icons/file-terminal';
</script>

<ArchiveSelect
	archivePath={$installConfig.zip_path}
	filterOptions={[
		{ name: '.exe', icon: AppWindow, folderOnly: false, filterExtensions: ['exe'] },
		{
			name: 'Executable',
			icon: FileTerminal,
			folderOnly: false,
			filterExtensions: ['exe', 'bat', 'cmd', 'ps1', 'sh', 'jar']
		}
	]}
/>
