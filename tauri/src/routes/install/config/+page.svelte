<script lang="ts">
    import { goto } from "$app/navigation";
    import DirectorySelect from "$lib/components/archive/DirectorySelect.svelte";
    import DisksSelect from "$lib/components/LibrarySelect.svelte";
    import InstallProgress from "$lib/components/progress/InstallProgress.svelte";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import { Label } from "$lib/components/ui/label";
    import { Switch } from "$lib/components/ui/switch";
    import { preferences } from "$lib/stores/preferences";
    import {
        ArrowLeft,
        FolderOpen,
        Image,
        Plus,
        RotateCcw,
        Settings,
        User,
        Users,
        X,
    } from "@lucide/svelte";
    import Install from "@lucide/svelte/icons/package-plus";
    import { open } from "@tauri-apps/plugin-dialog";
    import { onMount } from "svelte";
    import { installConfig, installRoute } from "../_store";
    import { commands, type InstallScope } from "$lib/bindings";

    let isLoading = $state(true);

    let showDirectorySelect = $state(false);
    let showDisksSelect = $state(false);
    let showInstallProgress = $state(false);

    let pathError = $state(false);
    let nameError = $state(false);

    let currentPathIndex = $state(0);
    let originalIcon = $installConfig.info.icon;

    let hasExe = $derived(() => {
        const source = $installConfig.source;
        if ("Archive" in source) {
            return source.Archive.exe_path !== null;
        } else if ("Folder" in source) {
            return source.Folder.exe_path !== null;
        } else if ("Executable" in source) {
            return true;
        }
        return false;
    });

    let archivePath = $derived(() => {
        const source = $installConfig.source;
        if ("Archive" in source) {
            return source.Archive.path;
        } else if ("Folder" in source) {
            return source.Folder.path;
        } else if ("Executable" in source) {
            return source.Executable;
        }
        return "";
    });

    let exePath = $derived(() => {
        const source = $installConfig.source;
        if ("Archive" in source) {
            return source.Archive.exe_path;
        } else if ("Folder" in source) {
            return source.Folder.exe_path;
        } else if ("Executable" in source) {
            return source.Executable;
        }
        return null;
    });

    onMount(async () => {
        isLoading = true;
        $installRoute = "/install/config";
        updateConfig();

        if (hasExe() && $installConfig.info.name === "") {
            const ep = exePath();
            if (ep) {
                const details = await commands.getMetadata({
                    archive_path: archivePath(),
                    executable_path: ep,
                    password: $installConfig.archive_password,
                });

                $installConfig.info.name = details.product_name;
                $installConfig.info.version = details.version;
                $installConfig.info.publisher = details.copyright;
                $installConfig.info.icon = details.icon_data_url;

                if (!$installConfig.config.custom_icon) {
                    originalIcon = $installConfig.info.icon;
                }
            }
        }
        isLoading = false;
    });

    const installModeOptions = [
        { label: "Current User", value: "current_user", icon: User },
        { label: "All Users", value: "all_users", icon: Users },
    ];

    function updateConfig() {
        $installConfig.install_scope =
            $preferences.install_preferences.install_scope;
        $installConfig.library_path =
            $preferences.install_preferences.library_path;

        let src;
        switch ($installConfig.install_scope) {
            case "current_user":
                src = $preferences.install_preferences.current_user;
                break;
            case "all_users":
                src = $preferences.install_preferences.all_users;
                break;
        }

        if (hasExe()) {
            $installConfig.config.desktop_shortcut = src.desktop_shortcut;
            $installConfig.config.registry_key = src.registry_key;
            $installConfig.config.start_menu_shortcut = src.start_menu_shortcut;
            $installConfig.config.path_entries = src.path_entries ? [] : null;
        } else {
            $installConfig.config.path_entries = src.path_entries ? [] : null;
        }
    }

    async function selectIcon() {
        const selected = await open({
            filters: [
                { name: "Icon Files", extensions: ["ico", "png", "exe"] },
            ],
        });
        if (selected) {
            $installConfig.info.icon = await commands.iconToBase64(selected);
            $installConfig.config.custom_icon = true;
        }
    }

    function restoreOriginalIcon() {
        $installConfig.info.icon = originalIcon;
        $installConfig.config.custom_icon = false;
    }

    function handleDirectorySelect(path: string) {
        if ($installConfig.config.path_entries) {
            $installConfig.config.path_entries[currentPathIndex] = path;
        }
    }

    async function handleInstallClick() {
        nameError = !$installConfig.info.name;
        pathError = !$installConfig.library_path;

        if (!nameError && !pathError) {
            showInstallProgress = true;
        }
    }
</script>

<div class="flex h-full flex-col">
    <div class="flex flex-1 flex-col gap-8 overflow-y-auto p-4">
        <div class="flex flex-col gap-4">
            <Card.Root class="relative">
                <Card.Header>
                    <Card.Title
                        class="flex items-center gap-2 text-lg font-semibold"
                    >
                        <Settings class="mr-2 size-4" />
                        App Details
                    </Card.Title>
                    <Card.Description class="text-sm">
                        Selected file: <span class="font-medium"
                            >{archivePath()}</span
                        >
                        {#if hasExe() && exePath() && !("Executable" in $installConfig.source)}
                            <br />Executable path:
                            <span class="font-medium">{exePath()}</span>
                        {/if}
                    </Card.Description>
                </Card.Header>
                <Card.Content>
                    {#if isLoading}
                        <div
                            class="bg-background/80 absolute inset-0 z-10 flex items-center justify-center rounded-lg backdrop-blur-sm"
                        >
                            <div class="flex flex-col items-center gap-4">
                                <div
                                    class="border-muted border-t-primary size-8 animate-spin rounded-full border-4"
                                ></div>
                                <p class="text-muted-foreground text-sm">
                                    Loading app details...
                                </p>
                            </div>
                        </div>
                    {/if}
                    <div class="flex flex-col gap-4">
                        {#if hasExe()}
                            <div class="flex items-center gap-4">
                                <Label class="w-20">Icon</Label>
                                <div class="flex items-center gap-2">
                                    <div
                                        class="flex size-12 items-center justify-center overflow-hidden rounded-lg border"
                                    >
                                        {#if $installConfig.info.icon}
                                            <img
                                                src={$installConfig.info.icon}
                                                alt="App Icon"
                                                class="size-12 object-contain"
                                            />
                                        {:else}
                                            <Image
                                                class="text-muted-foreground size-6"
                                            />
                                        {/if}
                                    </div>
                                    <Button
                                        variant="outline"
                                        size="sm"
                                        onclick={selectIcon}
                                    >
                                        <FolderOpen class="mr-2 size-4" />
                                        Browse
                                    </Button>
                                    {#if $installConfig.config.custom_icon}
                                        <Button
                                            variant="outline"
                                            size="sm"
                                            onclick={restoreOriginalIcon}
                                        >
                                            <RotateCcw class="mr-2 size-4" />
                                            Restore
                                        </Button>
                                    {/if}
                                </div>
                            </div>
                        {/if}
                        <div class="flex items-center gap-4">
                            <Label for="name" class="w-20">Name</Label>
                            <Input
                                id="name"
                                bind:value={$installConfig.info.name}
                                placeholder="App Name"
                                class={`flex-1 ${nameError ? "border-destructive" : ""}`}
                            />
                        </div>
                        {#if hasExe()}
                            <div class="flex items-center gap-4">
                                <Label for="publisher" class="w-20"
                                    >Publisher</Label
                                >
                                <Input
                                    id="publisher"
                                    bind:value={$installConfig.info.publisher}
                                    placeholder="Publisher (optional)"
                                    class="flex-1"
                                />
                            </div>
                            <div class="flex items-center gap-4">
                                <Label for="version" class="w-20">Version</Label
                                >
                                <Input
                                    id="version"
                                    bind:value={$installConfig.info.version}
                                    placeholder="Version (optional)"
                                    class="flex-1"
                                />
                            </div>
                        {/if}
                    </div>
                </Card.Content>
            </Card.Root>
            <Card.Root>
                <Card.Header>
                    <Card.Title
                        class="flex items-center gap-2 text-lg font-semibold"
                    >
                        <Settings class="mr-2 size-4" />
                        Install Options
                    </Card.Title>
                </Card.Header>
                <Card.Content>
                    <div class="flex flex-col gap-4">
                        <div class="flex flex-col gap-2">
                            <Label>Install Scope</Label>
                            <div class="flex gap-2">
                                {#each installModeOptions as option (option.value)}
                                    <Button
                                        variant={$installConfig.install_scope ===
                                        (option.value as InstallScope)
                                            ? "default"
                                            : "outline"}
                                        size="sm"
                                        onclick={() => {
                                            $installConfig.install_scope =
                                                option.value as InstallScope;
                                            updateConfig();
                                        }}
                                        class="flex items-center gap-2"
                                    >
                                        <option.icon class="size-4" />
                                        {option.label}
                                    </Button>
                                {/each}
                            </div>
                        </div>
                        <div class="flex items-center gap-4">
                            <Label for="library-path" class="w-24"
                                >Library Path</Label
                            >
                            <div class="flex flex-1 gap-2">
                                <Input
                                    id="library-path"
                                    bind:value={$installConfig.library_path}
                                    placeholder="Library Path"
                                    class={`flex-1 ${pathError ? "border-destructive" : ""}`}
                                />
                                <Button
                                    variant="outline"
                                    size="icon"
                                    onclick={() => (showDisksSelect = true)}
                                >
                                    <FolderOpen class="size-4" />
                                </Button>
                            </div>
                        </div>
                        <div class="flex flex-col gap-3">
                            {#if hasExe()}
                                <div class="flex items-center justify-between">
                                    <Label>Desktop Shortcut</Label>
                                    <Switch
                                        bind:checked={
                                            $installConfig.config
                                                .desktop_shortcut
                                        }
                                    />
                                </div>
                                <div class="flex items-center justify-between">
                                    <Label>Start Menu Shortcut</Label>
                                    <Switch
                                        bind:checked={
                                            $installConfig.config
                                                .start_menu_shortcut
                                        }
                                    />
                                </div>
                                <div class="flex items-center justify-between">
                                    <Label>Registry Key</Label>
                                    <Switch
                                        bind:checked={
                                            $installConfig.config.registry_key
                                        }
                                    />
                                </div>
                            {/if}
                            <div class="flex flex-col gap-2">
                                <div class="flex items-center justify-between">
                                    <Label>Add to PATH</Label>
                                    <Switch
                                        checked={$installConfig.config
                                            .path_entries !== null}
                                        onCheckedChange={(checked) => {
                                            if (checked) {
                                                $installConfig.config.path_entries =
                                                    [""];
                                            } else {
                                                $installConfig.config.path_entries =
                                                    null;
                                            }
                                        }}
                                    />
                                </div>
                                {#if $installConfig.config.path_entries !== null}
                                    <div class="ml-6 flex flex-col gap-2">
                                        {#each $installConfig.config.path_entries, index (index)}
                                            <div class="flex gap-2">
                                                <Input
                                                    bind:value={
                                                        $installConfig.config
                                                            .path_entries[index]
                                                    }
                                                    placeholder="PATH directory (optional)"
                                                    class="flex-1"
                                                />
                                                <Button
                                                    variant="outline"
                                                    size="icon"
                                                    onclick={() => {
                                                        currentPathIndex =
                                                            index;
                                                        showDirectorySelect = true;
                                                    }}
                                                >
                                                    <FolderOpen
                                                        class="size-4"
                                                    />
                                                </Button>
                                                {#if $installConfig.config.path_entries && $installConfig.config.path_entries.length > 1}
                                                    <Button
                                                        variant="outline"
                                                        size="icon"
                                                        onclick={() => {
                                                            if (
                                                                $installConfig
                                                                    .config
                                                                    .path_entries
                                                            ) {
                                                                $installConfig.config.path_entries =
                                                                    $installConfig.config.path_entries.filter(
                                                                        (
                                                                            _,
                                                                            i,
                                                                        ) =>
                                                                            i !==
                                                                            index,
                                                                    );
                                                            }
                                                        }}
                                                    >
                                                        <X class="size-4" />
                                                    </Button>
                                                {/if}
                                            </div>
                                        {/each}
                                        <Button
                                            variant="outline"
                                            size="sm"
                                            onclick={() => {
                                                if (
                                                    $installConfig.config
                                                        .path_entries
                                                ) {
                                                    $installConfig.config.path_entries =
                                                        [
                                                            ...$installConfig
                                                                .config
                                                                .path_entries,
                                                            "",
                                                        ];
                                                }
                                            }}
                                            class="self-start"
                                        >
                                            <Plus class="mr-2 size-4" />
                                            Add PATH Entry
                                        </Button>
                                    </div>
                                {/if}
                            </div>
                        </div>
                    </div>
                </Card.Content>
            </Card.Root>
        </div>
    </div>

    <div class="flex items-center justify-between border-t p-4">
        <Button
            onclick={() => goto("/install/preview")}
            variant="outline"
            class="flex items-center gap-2"
        >
            <ArrowLeft class="size-4" />
            Back
        </Button>
        <Button
            onclick={handleInstallClick}
            disabled={isLoading}
            class="flex items-center gap-2"
        >
            <Install class="size-4" />
            Install
        </Button>
    </div>
</div>

<DisksSelect
    bind:open={showDisksSelect}
    bind:selectedLibrary={$installConfig.library_path}
/>

<DirectorySelect
    archivePath={archivePath()}
    bind:open={showDirectorySelect}
    onSelect={handleDirectorySelect}
/>

<InstallProgress
    installConfig={$installConfig}
    bind:open={showInstallProgress}
/>
