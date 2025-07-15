<script lang="ts">
	import { page } from '$app/stores';
	import * as Sidebar from '$lib/components/ui/sidebar/index.js';
	import CircleFadingArrowUp from '@lucide/svelte/icons/circle-fading-arrow-up';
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
			icon: CircleFadingArrowUp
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

	const isCurrentRoute = (itemUrl: string, currentPath: string): boolean => {
		if (itemUrl === '/install') {
			return currentPath === '/install' || currentPath.startsWith('/install/');
		}
		return currentPath === itemUrl;
	};
</script>

<Sidebar.Root
	collapsible="icon"
	variant="sidebar"
	class="top-[var(--header-height)] h-[calc(100svh-var(--header-height))]"
>
	<Sidebar.Content>
		<Sidebar.Group>
			<Sidebar.GroupContent>
				<Sidebar.Menu>
					{#each mainItems as item (item.title)}
						<Sidebar.MenuItem>
							<div class="relative">
								{#if isCurrentRoute(item.url, $page.url.pathname)}
									<div
										class="bg-primary absolute top-1/2 left-0 h-4 w-[0.15rem] -translate-y-1/2 rounded-sm"
									></div>
								{/if}
								<Sidebar.MenuButton isActive={isCurrentRoute(item.url, $page.url.pathname)}>
									{#snippet child({ props })}
										<a href={item.url} {...props}>
											<item.icon />
											<span>{item.title}</span>
										</a>
									{/snippet}
								</Sidebar.MenuButton>
							</div>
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
							<div class="relative">
								{#if isCurrentRoute(item.url, $page.url.pathname)}
									<div
										class="bg-primary absolute top-1/2 left-0 h-4 w-[0.15rem] -translate-y-1/2 rounded-sm"
									></div>
								{/if}
								<Sidebar.MenuButton isActive={isCurrentRoute(item.url, $page.url.pathname)}>
									{#snippet child({ props })}
										<a href={item.url} {...props}>
											<item.icon />
											<span>{item.title}</span>
										</a>
									{/snippet}
								</Sidebar.MenuButton>
							</div>
						</Sidebar.MenuItem>
					{/each}
				</Sidebar.Menu>
			</Sidebar.GroupContent>
		</Sidebar.Group>
	</Sidebar.Content>
</Sidebar.Root>
