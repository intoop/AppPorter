<script lang="ts">
    import { commands, type InstallOptions, type Scope } from "$lib/bindings";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import { Label } from "$lib/components/ui/label";
    import * as Select from "$lib/components/ui/select/index.js";
    import { Switch } from "$lib/components/ui/switch";
    import { preferences } from "$lib/stores/preferences";
    import { settings } from "$lib/stores/settings";
    import { HardDrive, MonitorDown, Settings, User, Users } from "@lucide/svelte";
    import { setMode } from "mode-watcher";
    import { onMount, type Component } from "svelte";
    import { enable, disable } from "@tauri-apps/plugin-autostart";

    let initialSettings: typeof $settings | null = $state(null);
    let initialPreferences: typeof $preferences | null = $state(null);

    function cloneState<T>(value: T): T {
        return structuredClone(value);
    }

    const isSettingsChanged = $derived(() => {
        if (!initialSettings) return false;
        return JSON.stringify($settings) !== JSON.stringify(initialSettings);
    });

    const isPreferencesChanged = $derived(() => {
        if (!initialPreferences) return false;
        return JSON.stringify($preferences) !== JSON.stringify(initialPreferences);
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

    type NullableBoolean = boolean | null;
    type InstallOptionKey = Exclude<keyof InstallOptions, "installPath">;

    const installModeOptions: {
        label: string;
        value: Scope | null;
        icon: Component;
    }[] = [
        { label: "No Preference", value: null, icon: MonitorDown },
        { label: "Current User", value: "currentUser", icon: User },
        { label: "All Users", value: "allUsers", icon: Users },
    ];

    const booleanPreferenceOptions: {
        label: string;
        value: NullableBoolean;
    }[] = [
        { label: "No Preference", value: null },
        { label: "Enabled", value: true },
        { label: "Disabled", value: false },
    ];

    const installOptionRows: {
        label: string;
        key: InstallOptionKey;
    }[] = [
        { label: "Desktop Shortcut", key: "desktopShortcut" },
        { label: "Registry Key", key: "registryKey" },
        { label: "Start Menu Shortcut", key: "startMenuShortcut" },
        { label: "Add to PATH", key: "pathEntries" },
    ];

    function setInstallPath(scope: Scope, value: string) {
        $preferences.installPreferences[scope].installPath = value.trim() === "" ? null : value;
    }

    function setInstallOption(scope: Scope, key: InstallOptionKey, value: NullableBoolean) {
        $preferences.installPreferences[scope][key] = value;
    }

    onMount(async () => {
        initialSettings = cloneState($settings);
        initialPreferences = cloneState($preferences);
    });

    $effect(() => {
        if (!initialSettings || !isSettingsChanged()) return;

        const previousSettings = initialSettings;
        initialSettings = cloneState($settings);

        if ($settings.theme !== previousSettings.theme) {
            setMode($settings.theme);
        }

        if ($settings.contextMenu !== previousSettings.contextMenu) {
            if ($settings.contextMenu) {
                void commands.registerContextMenu();
            } else {
                void commands.unregisterContextMenu();
            }
        }

        if ($settings.autoStartup !== previousSettings.autoStartup) {
            if ($settings.autoStartup) {
                void enable();
            } else {
                void disable();
            }
        }

        void settings.save();
    });

    $effect(() => {
        if (!initialPreferences || !isPreferencesChanged()) return;

        initialPreferences = cloneState($preferences);
        void preferences.save();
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
                <Card.Title class="flex items-center gap-2 text-lg font-semibold">
                    <Settings class="mr-2 size-4" />
                    Basic Settings
                </Card.Title>
            </Card.Header>
            <Card.Content>
                <div class="flex flex-col gap-4">
                    <div class="flex flex-col gap-2">
                        <Label for="language" class="mb-1">Language</Label>
                        <Select.Root type="single" name="language" bind:value={$settings.language}>
                            <Select.Trigger id="language" class="w-full">
                                {languageTriggerContent}
                            </Select.Trigger>
                            <Select.Content>
                                {#each languageOptions as option (option.value)}
                                    <Select.Item value={option.value} label={option.label}>
                                        {option.label}
                                    </Select.Item>
                                {/each}
                            </Select.Content>
                        </Select.Root>
                    </div>
                    <div class="flex flex-col gap-2">
                        <Label for="theme" class="mb-1">Theme</Label>
                        <Select.Root type="single" name="theme" bind:value={$settings.theme}>
                            <Select.Trigger id="theme" class="w-full">
                                {themeTriggerContent}
                            </Select.Trigger>
                            <Select.Content>
                                {#each themeOptions as option (option.value)}
                                    <Select.Item value={option.value} label={option.label}>
                                        {option.label}
                                    </Select.Item>
                                {/each}
                            </Select.Content>
                        </Select.Root>
                    </div>
                    <div class="flex items-center justify-between">
                        <Label>Minimize to Tray</Label>
                        <Switch bind:checked={$settings.minimizeToTrayOnClose} />
                    </div>
                    <div class="flex items-center justify-between">
                        <Label>Auto Startup</Label>
                        <Switch
                            bind:checked={$settings.autoStartup}
                            disabled={!$settings.minimizeToTrayOnClose}
                        />
                    </div>
                    <div class="flex items-center justify-between">
                        <Label>Context Menu</Label>
                        <Switch bind:checked={$settings.contextMenu} />
                    </div>
                </div>
            </Card.Content>
        </Card.Root>

        <Card.Root>
            <Card.Header>
                <Card.Title class="flex items-center gap-2 text-lg font-semibold">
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
                                    variant={$preferences.installPreferences.scope === option.value
                                        ? "default"
                                        : "outline"}
                                    size="sm"
                                    onclick={() =>
                                        ($preferences.installPreferences.scope = option.value)}
                                    class="flex items-center gap-2"
                                >
                                    <option.icon class="size-4" />
                                    {option.label}
                                </Button>
                            {/each}
                        </div>
                    </div>
                    <div class="flex flex-col gap-4 md:flex-row">
                        <Card.Root class="flex-1">
                            <Card.Header>
                                <Card.Title class="flex items-center gap-2 font-medium">
                                    <User class="mr-2 size-4" />
                                    Current User
                                </Card.Title>
                            </Card.Header>
                            <Card.Content>
                                <div class="flex flex-col gap-3">
                                    <div class="flex items-center gap-2">
                                        <Input
                                            value={$preferences.installPreferences.currentUser
                                                .installPath ?? ""}
                                            oninput={(event) =>
                                                setInstallPath(
                                                    "currentUser",
                                                    event.currentTarget.value,
                                                )}
                                            placeholder="Install Path"
                                            class="flex-1"
                                        />
                                        <Button
                                            onclick={() => null}
                                            variant="outline"
                                            size="icon"
                                            class="shrink-0"
                                        >
                                            <HardDrive class="size-4" />
                                        </Button>
                                    </div>
                                    {#each installOptionRows as row (row.key)}
                                        <div class="flex flex-col gap-2">
                                            <Label>{row.label}</Label>
                                            <div class="grid grid-cols-3 gap-2">
                                                {#each booleanPreferenceOptions as option (option.label)}
                                                    <Button
                                                        variant={$preferences.installPreferences
                                                            .currentUser[row.key] === option.value
                                                            ? "default"
                                                            : "outline"}
                                                        size="sm"
                                                        onclick={() =>
                                                            setInstallOption(
                                                                "currentUser",
                                                                row.key,
                                                                option.value,
                                                            )}
                                                    >
                                                        {option.label}
                                                    </Button>
                                                {/each}
                                            </div>
                                        </div>
                                    {/each}
                                </div>
                            </Card.Content>
                        </Card.Root>
                        <Card.Root class="flex-1">
                            <Card.Header>
                                <Card.Title class="flex items-center gap-2 font-medium">
                                    <Users class="mr-2 size-4" />
                                    All Users
                                </Card.Title>
                            </Card.Header>
                            <Card.Content>
                                <div class="flex flex-col gap-3">
                                    <div class="flex items-center gap-2">
                                        <Input
                                            value={$preferences.installPreferences.allUsers
                                                .installPath ?? ""}
                                            oninput={(event) =>
                                                setInstallPath("allUsers", event.currentTarget.value)}
                                            placeholder="Install Path"
                                            class="flex-1"
                                        />
                                        <Button
                                            onclick={() => null}
                                            variant="outline"
                                            size="icon"
                                            class="shrink-0"
                                        >
                                            <HardDrive class="size-4" />
                                        </Button>
                                    </div>
                                    {#each installOptionRows as row (row.key)}
                                        <div class="flex flex-col gap-2">
                                            <Label>{row.label}</Label>
                                            <div class="grid grid-cols-3 gap-2">
                                                {#each booleanPreferenceOptions as option (option.label)}
                                                    <Button
                                                        variant={$preferences.installPreferences
                                                            .allUsers[row.key] === option.value
                                                            ? "default"
                                                            : "outline"}
                                                        size="sm"
                                                        onclick={() =>
                                                            setInstallOption(
                                                                "allUsers",
                                                                row.key,
                                                                option.value,
                                                            )}
                                                    >
                                                        {option.label}
                                                    </Button>
                                                {/each}
                                            </div>
                                        </div>
                                    {/each}
                                </div>
                            </Card.Content>
                        </Card.Root>
                    </div>
                </div>
            </Card.Content>
        </Card.Root>
    </div>
</div>
