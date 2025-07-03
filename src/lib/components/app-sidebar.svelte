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

<Sidebar.Root collapsible="icon">
	<Sidebar.Header>
		<Sidebar.Menu>
			<Sidebar.MenuItem>
				<Sidebar.MenuButton size="lg">
					<div class="flex aspect-square size-8 items-center justify-center rounded-lg">
						<img
							src="/appporter.svg"
							class="size-6 group-data-[collapsible=icon]:size-4"
							alt="AppPorter"
						/>
					</div>
					<div class="grid flex-1 text-left text-sm leading-tight">
						<span class="truncate font-semibold">AppPorter</span>
					</div>
				</Sidebar.MenuButton>
			</Sidebar.MenuItem>
		</Sidebar.Menu>
	</Sidebar.Header>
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
