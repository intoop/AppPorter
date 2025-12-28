<script lang="ts">
    import { commands } from "$lib/bindings";
    import { Button } from "$lib/components/ui/button/index.js";
    import { settingsStore } from "$lib/stores/settings";
    import { window as tauriWindow } from "$lib/utils";
    import { onMount } from "svelte";

    let isMaximized = $state(false);

    onMount(() => {
        tauriWindow.isMaximized().then((v: boolean) => (isMaximized = v));
        tauriWindow.onResized(() => {
            tauriWindow.isMaximized().then((v: boolean) => (isMaximized = v));
        });
    });

    function handleMinimize() {
        tauriWindow.minimize();
    }

    function handleMaximize() {
        if (isMaximized) {
            tauriWindow.unmaximize();
        } else {
            tauriWindow.maximize();
        }
    }

    function handleClose() {
        if ($settingsStore.minimize_to_tray_on_close) {
            tauriWindow.hide();
        } else {
            commands.exit(0);
        }
    }
</script>

<header
    class="bg-sidebar sticky top-0 flex h-10 w-full items-center"
    style="-webkit-app-region: drag"
>
    <div class="flex h-full w-full items-center gap-2 px-4">
        <div class="fixed left-3 flex items-center gap-2">
            <img src="/app-porter.svg" class="size-6" alt="AppPorter" />
            <span class="font-semibold">AppPorter</span>
        </div>
        <div
            class="fixed top-0 right-0 flex h-7"
            style="-webkit-app-region: no-drag"
        >
            <Button
                class="flex h-10 w-11 items-center justify-center rounded-none hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
                variant="ghost"
                size="icon"
                onclick={handleMinimize}
            >
                <span
                    class="windows-native-icon flex items-center justify-center text-base leading-none"
                    >&#xe921;</span
                >
            </Button>
            <Button
                class="flex h-10 w-11 items-center justify-center rounded-none hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
                variant="ghost"
                size="icon"
                onclick={handleMaximize}
            >
                {#if isMaximized}
                    <span
                        class="windows-native-icon flex items-center justify-center text-base leading-none"
                        >&#xe923;</span
                    >
                {:else}
                    <span
                        class="windows-native-icon flex items-center justify-center text-base leading-none"
                        >&#xe922;</span
                    >
                {/if}
            </Button>
            <Button
                class="group flex h-10 w-11 items-center justify-center rounded-none hover:bg-[#c42b1c] dark:hover:bg-[#c42b1c]"
                variant="ghost"
                size="icon"
                onclick={handleClose}
            >
                <span
                    class="windows-native-icon flex items-center justify-center text-base leading-none group-hover:text-white"
                    >&#xe8bb;</span
                >
            </Button>
        </div>
    </div>
</header>
