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

<header class="flex h-8 items-center">
    <div class="fixed left-3 flex gap-2">
        <img src="/appporter.svg" class="size-5" alt="AppPorter" />
        <span class="text-sm font-semibold">AppPorter</span>
    </div>
    <div class="fixed right-0 flex h-8" style="-webkit-app-region: no-drag">
        <button
            class="flex w-12 items-center justify-center hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
            onclick={handleMinimize}
        >
            <span class="windows-native-icon">&#xe921;</span>
        </button>
        <button
            class="flex w-12 items-center justify-center hover:bg-[#e9e9e9] dark:hover:bg-[#2d2d2d]"
            onclick={handleMaximize}
        >
            {#if isMaximized}
                <span class="windows-native-icon">&#xe923;</span>
            {:else}
                <span class="windows-native-icon">&#xe922;</span>
            {/if}
        </button>
        <button
            class="group flex w-12 items-center justify-center hover:bg-[#c42b1c] dark:hover:bg-[#c42b1c]"
            onclick={handleClose}
        >
            <span class="windows-native-icon group-hover:text-white">&#xe8bb;</span>
        </button>
    </div>
</header>
