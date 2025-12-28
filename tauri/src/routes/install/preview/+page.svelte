<script lang="ts">
    import { goto } from "$app/navigation";
    import ArchiveSelect from "$lib/components/archive/ArchiveSelect.svelte";
    import { Button } from "$lib/components/ui/button";
    import * as Drawer from "$lib/components/ui/drawer/index.js";
    import { AppWindow, FileSliders, FileTerminal } from "@lucide/svelte";
    import { onMount } from "svelte";
    import { installConfig, installRoute, isInstalling } from "../_store";
    import { commands } from "$lib/bindings";

    onMount(async () => {
        $installRoute = "/install/preview";
        if (
            "Archive" in $installConfig.source &&
            $installConfig.source.Archive.exe_path
        ) {
            selectedPath = $installConfig.source.Archive.exe_path;
        } else if (
            "Folder" in $installConfig.source &&
            $installConfig.source.Folder.exe_path
        ) {
            selectedPath = $installConfig.source.Folder.exe_path;
        }
    });

    let selectedPath = $state("");
    let isDrawerOpen = $state(false);

    function handleNoExecutable() {
        if ("Archive" in $installConfig.source) {
            $installConfig.source.Archive.exe_path = null;
        } else if ("Folder" in $installConfig.source) {
            $installConfig.source.Folder.exe_path = null;
        }
        goto("/install/config");
    }

    async function handleSelectAsInstaller() {
        try {
            isDrawerOpen = true;
            isInstalling.set(true);
            const source = $installConfig.source;
            let path: string;
            if ("Executable" in source) {
                path = source.Executable;
            } else if ("Archive" in source) {
                path = source.Archive.path;
            } else {
                path = source.Folder.path;
            }
            await commands.openProgramFromArchive(
                path,
                selectedPath,
                $installConfig.archive_password,
            );
            goto("/install/home");
        } finally {
            isInstalling.set(false);
            isDrawerOpen = false;
        }
    }

    function handleSelect() {
        if ("Archive" in $installConfig.source) {
            $installConfig.source.Archive.exe_path = selectedPath;
        } else if ("Folder" in $installConfig.source) {
            $installConfig.source.Folder.exe_path = selectedPath;
        }
        goto("/install/config");
    }
</script>

<div class="flex h-full flex-col">
    <div class="min-h-0 flex-1">
        <ArchiveSelect
            path={"Executable" in $installConfig.source
                ? $installConfig.source.Executable
                : "Archive" in $installConfig.source
                  ? $installConfig.source.Archive.path
                  : $installConfig.source.Folder.path}
            filterOptions={[
                {
                    name: ".exe",
                    icon: AppWindow,
                    folderOnly: false,
                    filterExtensions: ["exe"],
                },
                {
                    name: "Executable",
                    icon: FileTerminal,
                    folderOnly: false,
                    filterExtensions: ["exe", "bat", "cmd", "ps1", "sh", "jar"],
                },
            ]}
            selectExtensions={["*"]}
            bind:selectedPath
        />
    </div>

    <div class="px-4 pb-4">
        <div class="flex justify-between gap-2">
            <Button
                variant="outline"
                onclick={() => goto("/install/home")}
                class="h-8 text-sm">Back</Button
            >

            <div class="flex gap-2">
                <Button
                    variant="secondary"
                    onclick={handleNoExecutable}
                    class="h-8 text-sm">Skip</Button
                >

                <Button
                    variant="outline"
                    disabled={selectedPath === ""}
                    onclick={handleSelectAsInstaller}
                    class="h-8 text-sm"
                >
                    <FileSliders />
                    Installer
                </Button>

                <Button
                    variant="default"
                    disabled={selectedPath === ""}
                    onclick={handleSelect}
                    class="h-8 text-sm"
                >
                    <FileTerminal />
                    <span>Main Exe</span>
                </Button>
            </div>
        </div>
    </div>
</div>

<Drawer.Root bind:open={isDrawerOpen}>
    <Drawer.Content class="h-60">
        <div class="flex flex-col gap-4 p-6">
            <div class="flex items-center gap-3">
                <div
                    class="border-primary size-6 animate-spin rounded-full border-2 border-t-transparent"
                ></div>
                <h2 class="text-xl font-semibold">Running Installer</h2>
            </div>

            <div class="space-y-2">
                <p class="text-muted-foreground text-sm">
                    Executing installer:
                </p>
                <p class="bg-muted rounded p-2 font-mono text-sm break-all">
                    {selectedPath}
                </p>
            </div>

            <div class="space-y-2">
                <p class="text-muted-foreground text-sm">
                    Please follow the installer instructions in the popup
                    window.
                </p>
                <p class="text-muted-foreground text-xs">
                    This window will close automatically when the installation
                    is complete.
                </p>
            </div>
        </div>
    </Drawer.Content>
</Drawer.Root>
