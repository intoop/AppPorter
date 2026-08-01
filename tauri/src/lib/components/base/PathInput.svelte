<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import ComplexInput from "$lib/components/base/ComplexInput.svelte";
    import { File, FolderOpen } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";

    interface Props {
        id?: string;
        value?: string;
        error?: string;
        placeholder?: string;
        showLabel?: boolean;
        buttons?: "both" | "files" | "folders";
        size?: string;
        showClear?: boolean;
    }

    let {
        id,
        value = $bindable(""),
        error = $bindable(""),
        placeholder = "Enter a file or folder path",
        showLabel = false,
        buttons = "both",
        size,
        showClear = true,
    }: Props = $props();

    async function selectFolder() {
        const selected = await open({
            multiple: false,
            directory: true,
        });
        if (selected) {
            value = selected;
            error = "";
        }
    }

    async function selectFile() {
        const selected = await open({
            multiple: false,
            directory: false,
            filters: [{ name: "All Files", extensions: ["*"] }],
        });
        if (selected) {
            value = selected;
            error = "";
        }
    }
</script>

<div class={showLabel ? "flex flex-1 flex-col gap-2" : "flex flex-1 gap-2"}>
    <ComplexInput
        {id}
        bind:value
        bind:error
        {placeholder}
        class={size ? `h-${size}` : undefined}
        {showClear}
    />
    <div class="flex gap-2">
        {#if buttons !== "folders"}
            <Button
                onclick={selectFile}
                variant="outline"
                class={showLabel
                    ? size
                        ? `h-${size} flex-1`
                        : "flex-1"
                    : size
                      ? `size-${size}`
                      : undefined}
                size={showLabel ? undefined : "icon"}
            >
                <File />
                {#if showLabel}
                    Browse Files
                {/if}
            </Button>
        {/if}
        {#if buttons !== "files"}
            <Button
                onclick={selectFolder}
                variant="outline"
                class={showLabel
                    ? size
                        ? `h-${size} flex-1`
                        : "flex-1"
                    : size
                      ? `size-${size}`
                      : undefined}
                size={showLabel ? undefined : "icon"}
            >
                <FolderOpen />
                {#if showLabel}
                    Browse Folders
                {/if}
            </Button>
        {/if}
    </div>
</div>
