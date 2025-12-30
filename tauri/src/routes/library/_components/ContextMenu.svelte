<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
    import {
        Edit,
        Folder,
        MoreVertical,
        Play,
        Settings,
        Trash2,
    } from "@lucide/svelte";
    import { createEventDispatcher } from "svelte";
    import { activeState, modifyConfig } from "../modify/_store";
    import { commands, type LibraryApp } from "$lib/bindings";

    interface Props {
        item: LibraryApp;
        open: boolean;
    }
    let { item, open = $bindable(false) }: Props = $props();

    const hasExe = $derived(() => item.exe_path !== null);

    const dispatch = createEventDispatcher<{ loadLibrary: void }>();

    const menuItems = $derived(() => {
        const items = [
            {
                label: "Open",
                icon: Play,
                command: () => openApp(),
                visible: hasExe(),
            },
            {
                label: "Open Install Folder",
                icon: Folder,
                command: () => openInstallFolder(),
                visible: true,
            },
            {
                label: "Open Registry",
                icon: Settings,
                command: () => openRegistry(),
                visible: hasExe() && item.config.registry_key,
            },
            {
                label: "Modify",
                icon: Edit,
                command: () => handleModify(),
                visible: true,
            },
            {
                label: "Uninstall",
                icon: Trash2,
                command: () => handleUninstall(),
                visible: true,
            },
        ];
        return items;
    });

    async function handleModify() {
        $activeState = true;
        $modifyConfig = item;
        goto("/library/modify");
    }

    async function openApp() {
        if (hasExe()) {
            await commands.openApp(item);
        }
    }

    async function openInstallFolder() {
        await commands.openContentsFolder(item);
    }

    async function openRegistry() {
        if (hasExe()) {
            await commands.openAppRegistry(item);
        }
    }

    async function handleUninstall() {
        await commands.uninstallId(item.id);
        dispatch("loadLibrary");
    }
</script>

<DropdownMenu.Root bind:open>
    <DropdownMenu.Trigger>
        <Button variant="outline" size="icon" class="size-8">
            <MoreVertical class="size-4" />
        </Button>
    </DropdownMenu.Trigger>
    <DropdownMenu.Content class="w-48">
        {#each menuItems() as menuItem (`${menuItem.label}-${menuItem.visible}`)}
            {#if menuItem.visible}
                <DropdownMenu.Item
                    onclick={() => {
                        menuItem.command();
                        open = false;
                    }}
                    class="flex items-center gap-2"
                >
                    <menuItem.icon class="size-4" />
                    {menuItem.label}
                </DropdownMenu.Item>
            {/if}
        {/each}
    </DropdownMenu.Content>
</DropdownMenu.Root>
