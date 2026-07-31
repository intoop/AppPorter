<script lang="ts">
    import { page } from "$app/stores";
    import * as NavigationMenu from "$lib/components/ui/navigation-menu/index.js";
    import { cn } from "$lib/utils.js";
    import { CircleFadingArrowUp, Info, LibraryBig, House, Settings } from "@lucide/svelte";

    const navigationGroups = $derived([
        {
            id: "main",
            items: [
                {
                    title: "Home",
                    url: "/home",
                    icon: House,
                },
                {
                    title: "Updates",
                    url: "/updates",
                    icon: CircleFadingArrowUp,
                },
                {
                    title: "Apps",
                    url: "/apps",
                    icon: LibraryBig,
                },
                {
                    title: "Porters",
                    url: "/porters",
                    icon: LibraryBig,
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
                },
                {
                    title: "About",
                    url: "/about",
                    icon: Info,
                },
            ],
        },
    ]);

    const isCurrentRoute = (itemUrl: string): boolean => {
        return $page.url.pathname === itemUrl || $page.url.pathname.startsWith(itemUrl + "/");
    };
</script>

<nav class="flex h-14 border-b px-3">
    <NavigationMenu.Root viewport={false} class="max-w-none flex-1 justify-between">
        {#each navigationGroups as group (group.id)}
            <NavigationMenu.List class="gap-1">
                {#each group.items as item (item.title)}
                    {@const active = isCurrentRoute(item.url)}
                    <NavigationMenu.Item style="-webkit-app-region: no-drag">
                        <NavigationMenu.Link
                            href={item.url}
                            {active}
                            class={cn(
                                "h-12 w-18 flex-col justify-center gap-[0.15rem]",
                                "after:bg-primary after:absolute after:right-6 after:bottom-0.5 after:left-6 after:h-[0.15rem] after:scale-x-0 after:rounded-full after:transition-transform",
                                active &&
                                    "bg-primary/10 text-primary hover:bg-primary/10 after:scale-x-100",
                            )}
                            style="cursor: default"
                        >
                            <item.icon class="size-5" />
                            <span class="text-[0.7rem] leading-none">
                                {item.title}
                            </span>
                        </NavigationMenu.Link>
                    </NavigationMenu.Item>
                {/each}
            </NavigationMenu.List>
        {/each}
    </NavigationMenu.Root>
</nav>
