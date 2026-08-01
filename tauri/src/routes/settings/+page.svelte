<script lang="ts">
    import { commands, type Scope } from "$lib/bindings";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import * as Field from "$lib/components/ui/field/index.js";
    import PathInput from "$lib/components/base/PathInput.svelte";
    import * as Select from "$lib/components/ui/select/index.js";
    import { Switch } from "$lib/components/ui/switch";
    import { preferences } from "$lib/stores/preferences";
    import { settings } from "$lib/stores/settings";
    import { Columns3Cog, User, Users } from "@lucide/svelte";
    import { setMode } from "mode-watcher";
    import { onMount, type Component } from "svelte";
    import { enable, disable } from "@tauri-apps/plugin-autostart";
    import { open as openDialog } from "@tauri-apps/plugin-dialog";
    import { getVersion } from "@tauri-apps/api/app";
    import * as ButtonGroup from "$lib/components/ui/button-group/index.js";
    import { Badge } from "$lib/components/ui/badge/index.js";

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
        { label: "简体中文", value: "zhHans" },
        { label: "繁体中文", value: "zhHant" },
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

    const installScopeOptions: {
        label: string;
        value: Scope;
        icon: Component;
    }[] = [
        { label: "Current User", value: "currentUser", icon: User },
        { label: "All Users", value: "allUsers", icon: Users },
    ];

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
    const selectedInstallPath = $derived(
        $preferences.installPreferences[$preferences.installPreferences.scope].installPath,
    );

    function updateSelectedInstallPath(value: string) {
        $preferences.installPreferences[$preferences.installPreferences.scope].installPath = value;
    }
</script>

<div class="overflow-y-auto p-4">
    <div class="flex justify-center">
        <div class="flex w-full max-w-2xl flex-col gap-4">
            <Card.Root>
                <Card.Content>
                    <Field.Group class="gap-4">
                        <Field.Field orientation="horizontal">
                            <Field.Label for="language">Language</Field.Label>
                            <Select.Root
                                type="single"
                                name="language"
                                bind:value={$settings.language}
                            >
                                <Select.Trigger id="language" class="w-36">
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
                        </Field.Field>
                        <Field.Field orientation="horizontal">
                            <Field.Label for="theme">Theme</Field.Label>
                            <Select.Root type="single" name="theme" bind:value={$settings.theme}>
                                <Select.Trigger id="theme" class="w-36">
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
                        </Field.Field>
                        <Field.Field orientation="horizontal">
                            <Field.Label for="minimize-to-tray">Minimize to Tray</Field.Label>
                            <Switch
                                id="minimize-to-tray"
                                bind:checked={$settings.minimizeToTrayOnClose}
                            />
                        </Field.Field>
                        <Field.Field orientation="horizontal">
                            <Field.Label for="auto-startup">Auto Startup</Field.Label>
                            <Switch
                                id="auto-startup"
                                bind:checked={$settings.autoStartup}
                                disabled={!$settings.minimizeToTrayOnClose}
                            />
                        </Field.Field>
                        <Field.Field orientation="horizontal">
                            <Field.Label for="context-menu">Context Menu</Field.Label>
                            <Switch id="context-menu" bind:checked={$settings.contextMenu} />
                        </Field.Field>
                    </Field.Group>
                </Card.Content>
            </Card.Root>

            <Card.Root>
                <Card.Header>
                    <Card.Title>
                        <Field.Field orientation="horizontal" class="font-semibold">
                            <Columns3Cog class="size-4" />
                            Default Config
                        </Field.Field>
                    </Card.Title>
                </Card.Header>
                <Card.Content>
                    <Field.Group class="gap-4">
                        <Field.Field orientation="horizontal">
                            <Field.Label>Install Scope</Field.Label>
                            <ButtonGroup.Root>
                                {#each installScopeOptions as option (option.value)}
                                    <Button
                                        variant={$preferences.installPreferences.scope ===
                                        option.value
                                            ? "default"
                                            : "outline"}
                                        size="sm"
                                        onclick={() =>
                                            ($preferences.installPreferences.scope = option.value)}
                                        class="gap-2"
                                    >
                                        <option.icon />
                                        {option.label}
                                    </Button>
                                {/each}
                            </ButtonGroup.Root>
                        </Field.Field>
                        <Field.Field orientation="horizontal" class="gap-16">
                            <Field.Label for="install-path" class="flex-none!">
                                Install Path
                            </Field.Label>
                            <PathInput
                                id="install-path"
                                bind:value={
                                    () => selectedInstallPath, (v) => updateSelectedInstallPath(v)
                                }
                                placeholder="Install Path"
                                buttons="folders"
                                showClear={false}
                            />
                        </Field.Field>
                        <Card.Root>
                            <Card.Header>
                                <Card.Title>
                                    <Field.Field orientation="horizontal" class="font-semibold">
                                        <User class="size-4" />
                                        Current User
                                    </Field.Field>
                                </Card.Title>
                            </Card.Header>
                            <Card.Content>
                                <Field.Group class="gap-4">
                                    <Field.Field orientation="horizontal">
                                        <Field.Label for="current-user-desktop-shortcut">
                                            Desktop Shortcut
                                        </Field.Label>
                                        <Switch
                                            id="current-user-desktop-shortcut"
                                            bind:checked={
                                                $preferences.installPreferences.currentUser
                                                    .desktopShortcut
                                            }
                                        />
                                    </Field.Field>
                                    <Field.Field orientation="horizontal">
                                        <Field.Label for="current-user-registry-key">
                                            Registry Key
                                        </Field.Label>
                                        <Switch
                                            id="current-user-registry-key"
                                            bind:checked={
                                                $preferences.installPreferences.currentUser
                                                    .registryKey
                                            }
                                        />
                                    </Field.Field>
                                    <Field.Field orientation="horizontal">
                                        <Field.Label for="current-user-start-menu-shortcut">
                                            Start Menu Shortcut
                                        </Field.Label>
                                        <Switch
                                            id="current-user-start-menu-shortcut"
                                            bind:checked={
                                                $preferences.installPreferences.currentUser
                                                    .startMenuShortcut
                                            }
                                        />
                                    </Field.Field>
                                    <Field.Field orientation="horizontal">
                                        <Field.Label for="current-user-path-entries">
                                            Add to PATH
                                        </Field.Label>
                                        <Switch
                                            id="current-user-path-entries"
                                            bind:checked={
                                                $preferences.installPreferences.currentUser
                                                    .pathEntries
                                            }
                                        />
                                    </Field.Field>
                                </Field.Group>
                            </Card.Content>
                        </Card.Root>
                        <Card.Root>
                            <Card.Header>
                                <Card.Title>
                                    <Field.Field orientation="horizontal" class="font-semibold">
                                        <Users class="size-4" />
                                        All Users
                                    </Field.Field>
                                </Card.Title>
                            </Card.Header>
                            <Card.Content>
                                <Field.Group class="gap-4">
                                    <Field.Field orientation="horizontal">
                                        <Field.Label for="all-users-desktop-shortcut">
                                            Desktop Shortcut
                                        </Field.Label>
                                        <Switch
                                            id="all-users-desktop-shortcut"
                                            bind:checked={
                                                $preferences.installPreferences.allUsers
                                                    .desktopShortcut
                                            }
                                        />
                                    </Field.Field>
                                    <Field.Field orientation="horizontal">
                                        <Field.Label for="all-users-registry-key">
                                            Registry Key
                                        </Field.Label>
                                        <Switch
                                            id="all-users-registry-key"
                                            bind:checked={
                                                $preferences.installPreferences.allUsers.registryKey
                                            }
                                        />
                                    </Field.Field>
                                    <Field.Field orientation="horizontal">
                                        <Field.Label for="all-users-start-menu-shortcut">
                                            Start Menu Shortcut
                                        </Field.Label>
                                        <Switch
                                            id="all-users-start-menu-shortcut"
                                            bind:checked={
                                                $preferences.installPreferences.allUsers
                                                    .startMenuShortcut
                                            }
                                        />
                                    </Field.Field>
                                    <Field.Field orientation="horizontal">
                                        <Field.Label for="all-users-path-entries">
                                            Add to PATH
                                        </Field.Label>
                                        <Switch
                                            id="all-users-path-entries"
                                            bind:checked={
                                                $preferences.installPreferences.allUsers.pathEntries
                                            }
                                            size="sm"
                                        />
                                    </Field.Field>
                                </Field.Group>
                            </Card.Content>
                        </Card.Root>
                    </Field.Group>
                </Card.Content>
            </Card.Root>
            <div class="flex flex-col items-center gap-0.5">
                <img src="/appporter.svg" class="size-24" alt="AppPorter" />
                <h1 class="text-2xl font-semibold">AppPorter</h1>
                <p class="text-lg">
                    {await getVersion()}
                </p>
                <Badge
                    ><a href="https://github.com/intoop/AppPorter" target="_blank">GitHub</a></Badge
                >
            </div>
        </div>
    </div>
</div>
