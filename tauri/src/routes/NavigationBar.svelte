<script lang="ts">
    import { page } from "$app/stores";
    import * as NavigationMenu from "$lib/components/ui/navigation-menu/index.js";
    import { cn } from "$lib/utils.js";
    import { CircleFadingArrowUp, Info, LibraryBig, MonitorDown, Settings } from "@lucide/svelte";

    const navigationGroups = $derived([
        {
            id: "main",
            items: [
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
            ],
        },
        {
            id: "secondary",
            items: [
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
            ],
        },
    ]);

    const isCurrentRoute = (itemUrl: string, includeAll: boolean): boolean => {
        if (includeAll) {
            return $page.url.pathname === itemUrl || $page.url.pathname.startsWith(itemUrl + "/");
        }
        return $page.url.pathname === itemUrl;
    };
</script>

<nav class="bg-sidebar flex h-16 shrink-0 items-center border-b px-3">
    <NavigationMenu.Root viewport={false} class="max-w-none flex-1 justify-between">
        {#each navigationGroups as group (group.id)}
            <NavigationMenu.List class="flex-none justify-start gap-1">
                {#each group.items as item (item.title)}
                    {#if item.visible}
                        {@const active = isCurrentRoute(item.url, item.include_all)}
                        <NavigationMenu.Item>
                            <NavigationMenu.Link
                                href={item.url}
                                {active}
                                class={cn(
                                    "relative h-13 w-20 flex-col items-center justify-center gap-1 rounded-md px-2 py-1.5 text-xs font-medium",
                                    "after:bg-primary after:absolute after:right-3 after:bottom-1 after:left-3 after:h-0.5 after:scale-x-0 after:rounded-full after:transition-transform",
                                    "hover:bg-muted/80 focus:bg-muted/80",
                                    active &&
                                        "bg-primary/10 text-primary after:scale-x-100 hover:bg-primary/10 focus:bg-primary/10"
                                )}
                                style="cursor: default"
                            >
                                <item.icon class="size-5 shrink-0" />
                                <span class="max-w-full truncate text-[0.68rem] leading-none">
                                    {item.title}
                                </span>
                            </NavigationMenu.Link>
                        </NavigationMenu.Item>
                    {/if}
                {/each}
            </NavigationMenu.List>
        {/each}
    </NavigationMenu.Root>
</nav>
