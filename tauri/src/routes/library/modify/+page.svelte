<script lang="ts">
    import { goto } from "$app/navigation";
    import DirectorySelect from "$lib/components/archive/DirectorySelect.svelte";
    import DisksSelect from "$lib/components/LibrarySelect.svelte";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import { Label } from "$lib/components/ui/label";
    import { Switch } from "$lib/components/ui/switch";
    import {
        ArrowLeft,
        FolderOpen,
        Image,
        Plus,
        RotateCcw,
        Save,
        Settings,
        User,
        Users,
        X,
    } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import { onMount } from "svelte";
    import { activeState, modifyConfig, modifyConfigService } from "./_store";
    import { commands, type InstallScope } from "$lib/bindings";

    let isLoading = $state(false);
    let isDirectorySelectOpen = $state(false);
    let hasExe = $derived(() => $modifyConfig.exe_path !== null);
    let disksSelectOpen = $state(false);

    onMount(async () => {
        if (!$activeState) {
            goto("/library");
            return;
        }
    });

    let pathError = $state(false);
    let nameError = $state(false);
    let originalIcon = $modifyConfig.info.icon;

    const installModeOptions = [
        { label: "Current User", value: "current_user", icon: User },
        { label: "All Users", value: "all_users", icon: Users },
    ];

    $effect(() => {
        if (!$modifyConfig.config.custom_icon) {
            originalIcon = $modifyConfig.info.icon;
        }
    });

    async function selectIcon() {
        const selected = await open({
            filters: [
                { name: "Icon Files", extensions: ["ico", "png", "exe"] },
            ],
        });
        if (selected) {
            if (!$modifyConfig.config.custom_icon) {
                originalIcon = $modifyConfig.info.icon;
            }
            $modifyConfig.info.icon = await commands.iconToBase64(selected);
            $modifyConfig.config.custom_icon = true;
        }
    }

    function restoreOriginalIcon() {
        $modifyConfig.info.icon = originalIcon;
        $modifyConfig.config.custom_icon = false;
    }

    function handleDirectorySelect(path: string) {
        $modifyConfig.config.path_entries?.push(path);
    }

    async function handleSaveClick() {
        nameError = !$modifyConfig.info.name;
        pathError = !$modifyConfig.library_path;

        if (!nameError && !pathError) {
            isLoading = true;
            try {
                commands.modifyId($modifyConfig, $modifyConfig.id);
                goto("/library");
            } catch (error) {
                console.error("Failed to modify app:", error);
            } finally {
                isLoading = false;
                modifyConfigService.reset();
            }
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
                        App ID: <span class="font-medium"
                            >{$modifyConfig.id}</span
                        >
                        {#if hasExe()}
                            <br />Executable path:
                            <span class="font-medium"
                                >{$modifyConfig.exe_path}</span
                            >
                        {/if}
                    </Card.Description>
                </Card.Header>
                <Card.Content>
                    <div class="flex flex-col gap-4">
                        {#if hasExe()}
                            <div class="flex items-center gap-4">
                                <Label class="w-20">Icon</Label>
                                <div class="flex items-center gap-2">
                                    <div
                                        class="flex size-12 items-center justify-center overflow-hidden rounded-lg border"
                                    >
                                        {#if $modifyConfig.info.icon}
                                            <img
                                                src={$modifyConfig.info.icon}
                                                alt="App Icon"
                                                class="size-full object-contain"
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
                                        Select Icon
                                    </Button>
                                    {#if $modifyConfig.config.custom_icon}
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
                                bind:value={$modifyConfig.info.name}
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
                                    bind:value={$modifyConfig.info.publisher}
                                    placeholder="Publisher"
                                    class="flex-1"
                                />
                            </div>
                            <div class="flex items-center gap-4">
                                <Label for="version" class="w-20">Version</Label
                                >
                                <Input
                                    id="version"
                                    bind:value={$modifyConfig.info.version}
                                    placeholder="Version"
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
                        Modify Options
                    </Card.Title>
                </Card.Header>
                <Card.Content>
                    <div class="flex flex-col gap-4">
                        <div class="flex flex-col gap-2">
                            <Label>Install Scope</Label>
                            <div class="flex gap-2">
                                {#each installModeOptions as option (option.value)}
                                    <Button
                                        variant={$modifyConfig.install_scope ===
                                        option.value
                                            ? "default"
                                            : "outline"}
                                        size="sm"
                                        onclick={() =>
                                            ($modifyConfig.install_scope =
                                                option.value as InstallScope)}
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
                                    bind:value={$modifyConfig.library_path}
                                    placeholder="Library Path"
                                    class={`flex-1 ${pathError ? "border-destructive" : ""}`}
                                />
                                <Button
                                    variant="outline"
                                    size="icon"
                                    onclick={() => (disksSelectOpen = true)}
                                >
                                    <FolderOpen class="size-4" />
                                </Button>
                            </div>
                        </div>
                        <div class="flex flex-col gap-3">
                            {#if hasExe()}
                                <div class="flex items-center justify-between">
                                    <Label for="desktop-shortcut"
                                        >Desktop Shortcut</Label
                                    >
                                    <Switch
                                        id="desktop-shortcut"
                                        bind:checked={
                                            $modifyConfig.config
                                                .desktop_shortcut
                                        }
                                    />
                                </div>
                                <div class="flex items-center justify-between">
                                    <Label for="start-menu-shortcut"
                                        >Start Menu Shortcut</Label
                                    >
                                    <Switch
                                        id="start-menu-shortcut"
                                        bind:checked={
                                            $modifyConfig.config
                                                .start_menu_shortcut
                                        }
                                    />
                                </div>
                                <div class="flex items-center justify-between">
                                    <Label for="registry-key"
                                        >Registry Key</Label
                                    >
                                    <Switch
                                        id="registry-key"
                                        bind:checked={
                                            $modifyConfig.config.registry_key
                                        }
                                    />
                                </div>
                            {/if}
                            <div class="flex flex-col gap-2">
                                <div class="flex items-center justify-between">
                                    <Label for="path-entries">Add to PATH</Label
                                    >
                                    <Switch
                                        id="path-entries"
                                        checked={$modifyConfig.config
                                            .path_entries !== null}
                                        onCheckedChange={(checked) => {
                                            if (checked) {
                                                $modifyConfig.config.path_entries =
                                                    [];
                                            } else {
                                                $modifyConfig.config.path_entries =
                                                    null;
                                            }
                                        }}
                                    />
                                </div>
                                {#if $modifyConfig.config.path_entries !== null}
                                    <div class="flex flex-col gap-2">
                                        {#each $modifyConfig.config.path_entries as pathEntry, index (index)}
                                            <div
                                                class="flex items-center gap-2"
                                            >
                                                <Input
                                                    value={pathEntry}
                                                    readonly
                                                    class="flex-1"
                                                />
                                                <Button
                                                    variant="outline"
                                                    size="icon"
                                                    onclick={() => {
                                                        $modifyConfig.config.path_entries =
                                                            $modifyConfig.config.path_entries?.filter(
                                                                (_, i) =>
                                                                    i !== index,
                                                            ) || null;
                                                    }}
                                                >
                                                    <X class="size-4" />
                                                </Button>
                                            </div>
                                        {/each}
                                        <Button
                                            variant="outline"
                                            size="sm"
                                            onclick={() =>
                                                (isDirectorySelectOpen = true)}
                                            class="flex items-center gap-2"
                                        >
                                            <Plus class="size-4" />
                                            Add Directory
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
            onclick={() => goto("/library")}
            variant="outline"
            class="flex items-center gap-2"
        >
            <ArrowLeft class="size-4" />
            Back
        </Button>
        <Button
            onclick={handleSaveClick}
            disabled={isLoading}
            class="flex items-center gap-2"
        >
            <Save class="size-4" />
            {isLoading ? "Saving..." : "Save Changes"}
        </Button>
    </div>
</div>

<DisksSelect
    bind:open={disksSelectOpen}
    bind:selectedLibrary={$modifyConfig.library_path}
/>

<DirectorySelect
    archivePath=""
    bind:open={isDirectorySelectOpen}
    onSelect={handleDirectorySelect}
/>
