<script lang="ts">
    import { page } from "$app/stores";
    import * as Sidebar from "$lib/components/ui/sidebar/index.js";
    import {
        CircleFadingArrowUp,
        Info,
        LibraryBig,
        MonitorDown,
        Settings,
    } from "@lucide/svelte";

    const mainItems = $derived([
        {
            title: "Install",
            url: "/install",
            icon: MonitorDown,
            visible: true,
            include_all: true,
        },
        {
            title: "Updates",
            url: "/updates",
            icon: CircleFadingArrowUp,
            visible: true,
            include_all: false,
        },
        {
            title: "Apps",
            url: "/apps",
            icon: LibraryBig,
            visible: true,
            include_all: false,
        },
        {
            title: "Porters",
            url: "/porters",
            icon: LibraryBig,
            visible: true,
            include_all: false,
        },
    ]);

    const secondaryItems = $derived([
        {
            title: "Settings",
            url: "/settings",
            icon: Settings,
            visible: true,
            include_all: false,
        },
        {
            title: "About",
            url: "/about",
            icon: Info,
            visible: true,
            include_all: false,
        },
    ]);

    const isCurrentRoute = (itemUrl: string, includeAll: boolean): boolean => {
        if (includeAll) {
            return $page.url.pathname.startsWith(itemUrl + "/");
        }
        return $page.url.pathname === itemUrl;
    };
</script>

<Sidebar.Root
    collapsible="icon"
    variant="sidebar"
    class="top-(--header-height) h-[calc(100svh-var(--header-height))]"
>
    <Sidebar.Content>
        <Sidebar.Group>
            <Sidebar.GroupContent>
                <Sidebar.Menu>
                    {#each mainItems as item (item.title)}
                        {#if item.visible}
                            <Sidebar.MenuItem>
                                <div class="relative">
                                    {#if isCurrentRoute(item.url, item.include_all)}
                                        <div
                                            class="bg-primary absolute top-1/2 left-0 h-4 w-[0.15rem] -translate-y-1/2 rounded-sm"
                                        ></div>
                                    {/if}
                                    <Sidebar.MenuButton
                                        isActive={isCurrentRoute(
                                            item.url,
                                            item.include_all,
                                        )}
                                    >
                                        {#snippet child({ props })}
                                            <a
                                                href={item.url}
                                                {...props}
                                                style="cursor: default"
                                            >
                                                <item.icon />
                                                <span>{item.title}</span>
                                            </a>
                                        {/snippet}
                                    </Sidebar.MenuButton>
                                </div>
                            </Sidebar.MenuItem>
                        {/if}
                    {/each}
                </Sidebar.Menu>
            </Sidebar.GroupContent>
        </Sidebar.Group>
        <Sidebar.Group class="mt-auto">
            <Sidebar.GroupContent>
                <Sidebar.Menu>
                    {#each secondaryItems as item (item.title)}
                        {#if item.visible}
                            <Sidebar.MenuItem>
                                <div class="relative">
                                    {#if isCurrentRoute(item.url, item.include_all)}
                                        <div
                                            class="bg-primary absolute top-1/2 left-0 h-4 w-[0.15rem] -translate-y-1/2 rounded-sm"
                                        ></div>
                                    {/if}
                                    <Sidebar.MenuButton
                                        isActive={isCurrentRoute(
                                            item.url,
                                            item.include_all,
                                        )}
                                    >
                                        {#snippet child({ props })}
                                            <a
                                                href={item.url}
                                                {...props}
                                                style="cursor: default"
                                            >
                                                <item.icon />
                                                <span>{item.title}</span>
                                            </a>
                                        {/snippet}
                                    </Sidebar.MenuButton>
                                </div>
                            </Sidebar.MenuItem>
                        {/if}
                    {/each}
                </Sidebar.Menu>
            </Sidebar.GroupContent>
        </Sidebar.Group>
    </Sidebar.Content>
</Sidebar.Root>
