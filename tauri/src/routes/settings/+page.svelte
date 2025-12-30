<script lang="ts">
    import { commands, type InstallScope } from "$lib/bindings";
    import DisksSelect from "$lib/components/LibrarySelect.svelte";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import { Label } from "$lib/components/ui/label";
    import * as Select from "$lib/components/ui/select/index.js";
    import { Switch } from "$lib/components/ui/switch";
    import { preferences } from "$lib/stores/preferences";
    import { settings } from "$lib/stores/settings";
    import {
        HardDrive,
        MonitorDown,
        Settings,
        User,
        Users,
    } from "@lucide/svelte";
    import { setMode } from "mode-watcher";
    import { onMount, type Component } from "svelte";
    import { enable, disable } from "@tauri-apps/plugin-autostart";

    let initialSettings: typeof $settings | null = $state(null);
    let disksSelectOpen = $state(false);

    const isSettingsChanged = $derived(() => {
        if (!initialSettings) return false;
        return JSON.stringify($settings) !== JSON.stringify(initialSettings);
    });

    const languageOptions = [
        { label: "English", value: "en" },
        { label: "简体中文", value: "zh-hans" },
        { label: "繁体中文", value: "zh-hant" },
        { label: "Français", value: "fr" },
        { label: "Deutsch", value: "de" },
        { label: "Español", value: "es" },
        { label: "日本語", value: "ja" },
        { label: "한국어", value: "ko" },
        { label: "Русский", value: "ru" },
    ];

    const themeOptions = [
        { label: "System", value: "system" },
        { label: "Light", value: "light" },
        { label: "Dark", value: "dark" },
    ];

    const installModeOptions: {
        label: string;
        value: InstallScope;
        icon: Component;
    }[] = [
        { label: "Current User", value: "current_user", icon: User },
        { label: "All Users", value: "all_users", icon: Users },
    ];

    onMount(async () => {
        initialSettings = $settings;
    });

    $effect(() => {
        if (isSettingsChanged()) {
            settings.save();
        }
    });

    $effect(() => {
        if (initialSettings && $settings.theme !== initialSettings?.theme) {
            setMode($settings.theme);
            initialSettings = $settings;
        }
    });

    $effect(() => {
        if (
            initialSettings &&
            $settings.context_menu !== initialSettings.context_menu
        ) {
            if ($settings.context_menu) {
                commands.registerContextMenu();
            } else {
                commands.unregisterContextMenu();
            }
            initialSettings = $settings;
        }
    });

    $effect(() => {
        if (
            initialSettings &&
            $settings.auto_startup !== initialSettings.auto_startup
        ) {
            if ($settings.auto_startup) {
                enable();
            } else {
                disable();
            }
            initialSettings = $settings;
        }
    });

    const languageTriggerContent = $derived(
        languageOptions.find((o) => o.value === $settings.language)?.label,
    );
    const themeTriggerContent = $derived(
        themeOptions.find((o) => o.value === $settings.theme)?.label,
    );
</script>

<div class="flex h-full flex-col gap-8 overflow-y-auto p-4">
    <div class="flex flex-col gap-4">
        <Card.Root>
            <Card.Header>
                <Card.Title
                    class="flex items-center gap-2 text-lg font-semibold"
                >
                    <Settings class="mr-2 size-4" />
                    Basic Settings
                </Card.Title>
            </Card.Header>
            <Card.Content>
                <div class="flex flex-col gap-4">
                    <div class="flex flex-col gap-2">
                        <Label for="language" class="mb-1">Language</Label>
                        <Select.Root
                            type="single"
                            name="language"
                            bind:value={$settings.language}
                        >
                            <Select.Trigger id="language" class="w-full">
                                {languageTriggerContent}
                            </Select.Trigger>
                            <Select.Content>
                                {#each languageOptions as option (option.value)}
                                    <Select.Item
                                        value={option.value}
                                        label={option.label}
                                    >
                                        {option.label}
                                    </Select.Item>
                                {/each}
                            </Select.Content>
                        </Select.Root>
                    </div>
                    <div class="flex flex-col gap-2">
                        <Label for="theme" class="mb-1">Theme</Label>
                        <Select.Root
                            type="single"
                            name="theme"
                            bind:value={$settings.theme}
                        >
                            <Select.Trigger id="theme" class="w-full">
                                {themeTriggerContent}
                            </Select.Trigger>
                            <Select.Content>
                                {#each themeOptions as option (option.value)}
                                    <Select.Item
                                        value={option.value}
                                        label={option.label}
                                    >
                                        {option.label}
                                    </Select.Item>
                                {/each}
                            </Select.Content>
                        </Select.Root>
                    </div>
                    <div class="flex items-center justify-between">
                        <Label>Minimize to Tray</Label>
                        <Switch
                            bind:checked={$settings.minimize_to_tray_on_close}
                        />
                    </div>
                    <div class="flex items-center justify-between">
                        <Label>Auto Startup</Label>
                        <Switch
                            bind:checked={$settings.auto_startup}
                            disabled={!$settings.minimize_to_tray_on_close}
                        />
                    </div>
                    <div class="flex items-center justify-between">
                        <Label>Context Menu</Label>
                        <Switch bind:checked={$settings.context_menu} />
                    </div>
                </div>
            </Card.Content>
        </Card.Root>

        <Card.Root>
            <Card.Header>
                <Card.Title
                    class="flex items-center gap-2 text-lg font-semibold"
                >
                    <MonitorDown class="mr-2 size-4" />
                    App Installation
                </Card.Title>
            </Card.Header>
            <Card.Content>
                <div class="flex flex-col gap-4">
                    <div class="flex flex-col gap-2">
                        <Label class="mb-1">Default Install Mode</Label>
                        <div class="flex gap-2">
                            {#each installModeOptions as option (option.value)}
                                <Button
                                    variant={$preferences.install_preferences
                                        .install_scope === option.value
                                        ? "default"
                                        : "outline"}
                                    size="sm"
                                    onclick={() =>
                                        ($preferences.install_preferences.install_scope =
                                            option.value)}
                                    class="flex items-center gap-2"
                                >
                                    <option.icon class="size-4" />
                                    {option.label}
                                </Button>
                            {/each}
                        </div>
                    </div>
                    <div class="flex items-center gap-2">
                        <Input
                            bind:value={
                                $preferences.install_preferences.library_path
                            }
                            placeholder="Library"
                            class="flex-1"
                            readonly
                        />
                        <Button
                            onclick={() => (disksSelectOpen = true)}
                            variant="outline"
                            size="icon"
                            class="shrink-0"
                        >
                            <HardDrive class="size-4" />
                        </Button>
                    </div>
                    <div class="flex flex-col gap-4 md:flex-row">
                        <Card.Root class="flex-1">
                            <Card.Header>
                                <Card.Title
                                    class="flex items-center gap-2 font-medium"
                                >
                                    <User class="mr-2 size-4" />
                                    Current User
                                </Card.Title>
                            </Card.Header>
                            <Card.Content>
                                <div class="flex flex-col gap-3">
                                    <div
                                        class="flex items-center justify-between"
                                    >
                                        <Label>Desktop Shortcut</Label>
                                        <Switch
                                            bind:checked={
                                                $preferences.install_preferences
                                                    .current_user
                                                    .desktop_shortcut
                                            }
                                        />
                                    </div>
                                    <div
                                        class="flex items-center justify-between"
                                    >
                                        <Label>Registry Key</Label>
                                        <Switch
                                            bind:checked={
                                                $preferences.install_preferences
                                                    .current_user.registry_key
                                            }
                                        />
                                    </div>
                                    <div
                                        class="flex items-center justify-between"
                                    >
                                        <Label>Start Menu Shortcut</Label>
                                        <Switch
                                            bind:checked={
                                                $preferences.install_preferences
                                                    .current_user
                                                    .start_menu_shortcut
                                            }
                                        />
                                    </div>
                                    <div
                                        class="flex items-center justify-between"
                                    >
                                        <Label>Add to PATH</Label>
                                        <Switch
                                            bind:checked={
                                                $preferences.install_preferences
                                                    .current_user.path_entries
                                            }
                                        />
                                    </div>
                                </div>
                            </Card.Content>
                        </Card.Root>
                        <Card.Root class="flex-1">
                            <Card.Header>
                                <Card.Title
                                    class="flex items-center gap-2 font-medium"
                                >
                                    <Users class="mr-2 size-4" />
                                    All Users
                                </Card.Title>
                            </Card.Header>
                            <Card.Content>
                                <div class="flex flex-col gap-3">
                                    <div
                                        class="flex items-center justify-between"
                                    >
                                        <Label>Desktop Shortcut</Label>
                                        <Switch
                                            bind:checked={
                                                $preferences.install_preferences
                                                    .all_users.desktop_shortcut
                                            }
                                        />
                                    </div>
                                    <div
                                        class="flex items-center justify-between"
                                    >
                                        <Label>Registry Key</Label>
                                        <Switch
                                            bind:checked={
                                                $preferences.install_preferences
                                                    .all_users.registry_key
                                            }
                                        />
                                    </div>
                                    <div
                                        class="flex items-center justify-between"
                                    >
                                        <Label>Start Menu Shortcut</Label>
                                        <Switch
                                            bind:checked={
                                                $preferences.install_preferences
                                                    .all_users
                                                    .start_menu_shortcut
                                            }
                                        />
                                    </div>
                                    <div
                                        class="flex items-center justify-between"
                                    >
                                        <Label>Add to PATH</Label>
                                        <Switch
                                            bind:checked={
                                                $preferences.install_preferences
                                                    .all_users.path_entries
                                            }
                                        />
                                    </div>
                                </div>
                            </Card.Content>
                        </Card.Root>
                    </div>
                </div>
            </Card.Content>
        </Card.Root>
    </div>
</div>

<DisksSelect
    bind:open={disksSelectOpen}
    bind:selectedLibrary={$preferences.install_preferences.library_path}
/>
