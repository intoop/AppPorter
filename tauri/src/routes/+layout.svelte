<script lang="ts">
    import { page } from "$app/stores";
    import AppHeader from "$lib/components/app/Header.svelte";
    import AppSidebar from "$lib/components/app/Sidebar.svelte";
    import * as Sidebar from "$lib/components/ui/sidebar/index.js";
    import { Toaster } from "$lib/components/ui/sonner/index.js";
    import * as Dialog from "$lib/components/ui/dialog/index.js";
    import { Button } from "$lib/components/ui/button";
    import { env } from "$lib/stores/env";
    import { library } from "$lib/stores/library";
    import { settings } from "$lib/stores/settings";
    import { showError } from "$lib/utils/error";
    import { applyTheme } from "$lib/utils/theme.js";
    import { listen } from "@tauri-apps/api/event";
    import { ModeWatcher } from "mode-watcher";
    import { onMount } from "svelte";
    import "../app.css";
    import { commands } from "$lib/bindings";
    import { isInstalling } from "./install/_store";
    import { window } from "$lib/utils";

    let { children } = $props();

    let showCloseConfirmDialog = $state(false);

    const getPageTitle = (pathname: string): string => {
        const routeTitleMap: Record<string, string> = {
            "/install": "Install",
            "/install/home": "Install",
            "/install/preview": "Preview",
            "/install/config": "Config",
            "/library": "Library",
            "/library/modify/app": "App Modify",
            "/library/modify/tool": "Tool Modify",
            "/updates": "Updates",
            "/settings": "Settings",
            "/about": "About",
        };

        if (routeTitleMap[pathname]) {
            return routeTitleMap[pathname];
        }

        return "UniPorter";
    };
    const currentTitle = $derived(getPageTitle($page.url.pathname));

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
        globalThis.window.addEventListener(
            "unhandledrejection",
            handleRejection,
        );

        const applySystemTheme = async () => {
            const accentColor = await commands.getAccentColor();
            if (
                accentColor &&
                typeof accentColor === "string" &&
                accentColor.startsWith("#")
            ) {
                applyTheme(accentColor);
            }
        };

        env.load();
        settings.load();
        library.load();

        applySystemTheme();

        const observer = new MutationObserver((mutations) => {
            mutations.forEach((mutation) => {
                if (
                    mutation.type === "attributes" &&
                    mutation.attributeName === "class"
                ) {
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

        commands.getAccentColor();

        return () => {
            document.removeEventListener("auxclick", handleAuxClick);
            globalThis.window.removeEventListener("error", handleError);
            globalThis.window.removeEventListener(
                "unhandledrejection",
                handleRejection,
            );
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

<div class="h-screen overflow-hidden [--header-height:2.5rem]">
    <Sidebar.Provider class="flex h-full flex-col">
        <AppHeader />
        <div class="flex flex-1 overflow-hidden">
            <AppSidebar />
            <div
                class="bg-background flex size-full flex-col rounded-tl-lg border-t border-l"
            >
                <div class="border-b p-4">
                    <h1 class="text-xl font-semibold">{currentTitle}</h1>
                </div>
                <main class="min-h-0 flex-1">
                    {@render children?.()}
                </main>
            </div>
        </div>
    </Sidebar.Provider>
</div>

<Dialog.Root bind:open={showCloseConfirmDialog}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Installation in Progress</Dialog.Title>
            <Dialog.Description>
                An installation is currently in progress. Are you sure you want
                to close the application? This may cause the installation to
                fail or leave the system in an inconsistent state.
            </Dialog.Description>
        </Dialog.Header>
        <div class="flex justify-end gap-2">
            <Button variant="outline" onclick={handleCancelClose}>Cancel</Button
            >
            <Button variant="destructive" onclick={handleForceClose}
                >Force Close</Button
            >
        </div>
    </Dialog.Content>
</Dialog.Root>

<svelte:window on:contextmenu|preventDefault />
<ModeWatcher />
<Toaster />
