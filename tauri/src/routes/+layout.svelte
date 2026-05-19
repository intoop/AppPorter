<script lang="ts">
    import AppHeader from "./Header.svelte";
    import AppNavigation from "./NavigationBar.svelte";
    import { Toaster } from "$lib/components/ui/sonner/index.js";
    import * as Dialog from "$lib/components/ui/dialog/index.js";
    import { Button } from "$lib/components/ui/button";
    import { settings } from "$lib/stores/settings";
    import { showError } from "$lib/utils/error";
    import { applyTheme } from "$lib/utils/theme.js";
    import { listen } from "@tauri-apps/api/event";
    import { ModeWatcher } from "mode-watcher";
    import { onMount } from "svelte";
    import ConfigDrawer from "$lib/components/operation/Config.svelte";
    import "../app.css";
    import { commands } from "$lib/bindings";
    import { window } from "$lib/utils";

    let { children } = $props();

    let showCloseConfirmDialog = $state(false);
    let configDrawerOpen = $state(false);

    onMount(() => {
        const handleAuxClick = (event: MouseEvent) => {
            if (event.button === 1) {
                event.preventDefault();
            }
        };
        document.addEventListener("auxclick", handleAuxClick);

        const handleError = (event: ErrorEvent) => {
            showError(event.error || event.message);
        };
        globalThis.window.addEventListener("error", handleError);

        const handleRejection = (event: PromiseRejectionEvent) => {
            showError(event.reason);
        };
        globalThis.window.addEventListener("unhandledrejection", handleRejection);

        const applySystemTheme = async () => {
            const accentColor = await commands.getAccentColor();
            if (accentColor && typeof accentColor === "string" && accentColor.startsWith("#")) {
                applyTheme(accentColor);
            }
        };

        settings.load();

        applySystemTheme();

        const observer = new MutationObserver((mutations) => {
            mutations.forEach((mutation) => {
                if (mutation.type === "attributes" && mutation.attributeName === "class") {
                    applySystemTheme();
                }
            });
        });

        observer.observe(document.documentElement, {
            attributes: true,
            attributeFilter: ["class"],
        });

        let unlistenThemeChange: (() => void) | null = null;
        listen("theme-color-changed", (event) => {
            const accentColor = event.payload as string;
            if (accentColor && accentColor.startsWith("#")) {
                applyTheme(accentColor);
            }
        }).then((unlisten) => {
            unlistenThemeChange = unlisten;
        });

        let unlistenCloseRequested: (() => void) | null = null;
        window
            .onCloseRequested(async (event) => {
                const installing = await new Promise<boolean>((resolve) => {
                    const unsubscribe = isInstalling.subscribe((value) => {
                        resolve(value);
                        unsubscribe();
                    });
                });

                if (installing) {
                    event.preventDefault();
                    showCloseConfirmDialog = true;
                }
            })
            .then((unlisten) => {
                unlistenCloseRequested = unlisten;
            });

        const init = async () => {
            await commands.getAccentColor();

            await commands.initAppDatabase();
            await commands.indexPorters();
        };
        init();

        return () => {
            document.removeEventListener("auxclick", handleAuxClick);
            globalThis.window.removeEventListener("error", handleError);
            globalThis.window.removeEventListener("unhandledrejection", handleRejection);
            observer.disconnect();
            if (unlistenThemeChange) {
                unlistenThemeChange();
            }
            if (unlistenCloseRequested) {
                unlistenCloseRequested();
            }
        };
    });

    async function handleForceClose() {
        showCloseConfirmDialog = false;
        await window.close();
    }

    function handleCancelClose() {
        showCloseConfirmDialog = false;
    }
</script>

<div class="h-screen overflow-hidden">
    <div class="flex h-full flex-col">
        <div style="-webkit-app-region: drag">
            <AppHeader />
            <AppNavigation />
        </div>
        <div class="min-h-0 flex-1 overflow-hidden">
            <div class="bg-background flex size-full flex-col">
                <main class="min-h-0 flex-1 overflow-auto">
                    {@render children?.()}
                </main>
            </div>
        </div>
    </div>
</div>

<ConfigDrawer bind:open={configDrawerOpen} />

<Dialog.Root bind:open={showCloseConfirmDialog}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Installation in Progress</Dialog.Title>
            <Dialog.Description>
                An installation is currently in progress. Are you sure you want to close the
                application? This may cause the installation to fail or leave the system in an
                inconsistent state.
            </Dialog.Description>
        </Dialog.Header>
        <div class="flex justify-end gap-2">
            <Button variant="outline" onclick={handleCancelClose}>Cancel</Button>
            <Button variant="destructive" onclick={handleForceClose}>Force Close</Button>
        </div>
    </Dialog.Content>
</Dialog.Root>

<svelte:window on:contextmenu|preventDefault />
<ModeWatcher />
<Toaster />
