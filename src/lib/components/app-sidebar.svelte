<script lang="ts">
	import * as Sidebar from '$lib/components/ui/sidebar/index.js';
	import Download from '@lucide/svelte/icons/download';
	import Info from '@lucide/svelte/icons/info';
	import LibraryBig from '@lucide/svelte/icons/library-big';
	import MonitorDown from '@lucide/svelte/icons/monitor-down';
	import Settings from '@lucide/svelte/icons/settings';

	const mainItems = [
		{
			title: 'Install',
			url: '/install',
			icon: MonitorDown
		},
		{
			title: 'Library',
			url: '/library',
			icon: LibraryBig
		},
		{
			title: 'Updates',
			url: '/updates',
			icon: Download
		}
	];

	const secondaryItems = [
		{
			title: 'Settings',
			url: '/settings',
			icon: Settings
		},
		{
			title: 'About',
			url: '/about',
			icon: Info
		}
	];
</script>

<Sidebar.Root
	collapsible="icon"
	variant="floating"
	class="top-[var(--header-height)] h-[calc(100svh-var(--header-height))]"
>
	<Sidebar.Content>
		<Sidebar.Group>
			<Sidebar.GroupContent>
				<Sidebar.Menu>
					{#each mainItems as item (item.title)}
						<Sidebar.MenuItem>
							<Sidebar.MenuButton>
								{#snippet child({ props })}
									<a href={item.url} {...props}>
										<item.icon />
										<span>{item.title}</span>
									</a>
								{/snippet}
							</Sidebar.MenuButton>
						</Sidebar.MenuItem>
					{/each}
				</Sidebar.Menu>
			</Sidebar.GroupContent>
		</Sidebar.Group>
		<Sidebar.Group class="mt-auto">
			<Sidebar.GroupContent>
				<Sidebar.Menu>
					{#each secondaryItems as item (item.title)}
						<Sidebar.MenuItem>
							<Sidebar.MenuButton>
								{#snippet child({ props })}
									<a href={item.url} {...props}>
										<item.icon />
										<span>{item.title}</span>
									</a>
								{/snippet}
							</Sidebar.MenuButton>
						</Sidebar.MenuItem>
					{/each}
				</Sidebar.Menu>
			</Sidebar.GroupContent>
		</Sidebar.Group>
	</Sidebar.Content>
</Sidebar.Root>
