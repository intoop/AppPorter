<script lang="ts">
    import { commands } from "$lib/bindings";
    import { settingsStore } from "$lib/stores/settings";
    import { window } from "$lib/utils/window";
    import { onMount } from "svelte";

    let isMaximized = $state(false);

    onMount(() => {
        window.isMaximized().then((v: boolean) => (isMaximized = v));
        window.onResized(() => {
            window.isMaximized().then((v: boolean) => (isMaximized = v));
        });
    });

    function handleMinimize() {
        window.minimize();
    }

    function handleMaximize() {
        if (isMaximized) {
            window.unmaximize();
        } else {
            window.maximize();
        }
    }

    function handleClose() {
        if ($settingsStore.minimizeToTrayOnClose) {
            window.hide();
        } else {
            commands.exit(0);
        }
    }
</script>

<header class="bg-sidebar sticky top-0 flex h-8 w-full items-center">
    <div class="flex h-full w-full items-center gap-2 px-4">
        <div class="fixed left-3 flex items-center gap-2">
            <img src="/appporter.svg" class="size-5" alt="AppPorter" />
            <span class="font-semibold text-sm">AppPorter</span>
        </div>
        <div class="fixed top-0 right-0 flex h-8" style="-webkit-app-region: no-drag">
            <button
                type="button"
                class="flex w-12 h-full items-center justify-center hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
                onclick={handleMinimize}
            >
                <span
                    class="windows-native-icon flex items-center justify-center text-base leading-none"
                    >&#xe921;</span
                >
            </button>
            <button
                type="button"
                class="flex w-12 h-full items-center justify-center hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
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
            </button>
            <button
                type="button"
                class="group flex w-12 h-full items-center justify-center hover:bg-[#c42b1c] dark:hover:bg-[#c42b1c]"
                onclick={handleClose}
            >
                <span
                    class="windows-native-icon flex items-center justify-center text-base leading-none group-hover:text-white"
                    >&#xe8bb;</span
                >
            </button>
        </div>
    </div>
</header>
