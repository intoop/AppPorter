<script lang="ts">
    import * as Alert from "$lib/components/ui/alert/index.js";
    import * as InputGroup from "$lib/components/ui/input-group";
    import { AlertCircle, Clipboard, X } from "@lucide/svelte";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";
    import * as ContextMenu from "$lib/components/ui/context-menu/index.js";

    interface Props {
        id?: string;
        value?: string;
        error?: string;
        placeholder?: string;
        class?: string;
        showClear?: boolean;
    }

    let {
        id,
        value = $bindable(""),
        error = $bindable(""),
        placeholder = "",
        class: className = "",
        showClear = true,
    }: Props = $props();

    async function handlePaste() {
        const text = await readText();
        if (text) {
            value = text;
            error = "";
        }
    }

    function handleClear() {
        value = "";
        error = "";
    }

    async function handleContextMenuCut() {
        document.execCommand("cut");
    }

    async function handleContextMenuCopy() {
        document.execCommand("copy");
    }

    async function handleContextMenuPaste() {
        document.execCommand("insertText", false, await readText());
    }

    function handleContextMenuSelectAll() {
        document.execCommand("selectAll");
    }
</script>

<div class="flex flex-1 flex-col">
    <ContextMenu.Root>
        <ContextMenu.Content onOpenAutoFocus={(e) => e.preventDefault()}>
            <ContextMenu.Item onclick={handleContextMenuCut}>
                Cut
                <ContextMenu.Shortcut>Ctrl+X</ContextMenu.Shortcut>
            </ContextMenu.Item>
            <ContextMenu.Item onclick={handleContextMenuCopy}>
                Copy
                <ContextMenu.Shortcut>Ctrl+C</ContextMenu.Shortcut>
            </ContextMenu.Item>
            <ContextMenu.Item onclick={handleContextMenuPaste}>
                Paste
                <ContextMenu.Shortcut>Ctrl+V</ContextMenu.Shortcut>
            </ContextMenu.Item>
            <ContextMenu.Separator />
            <ContextMenu.Item onclick={handleContextMenuSelectAll}>
                Select All
                <ContextMenu.Shortcut>Ctrl+A</ContextMenu.Shortcut>
            </ContextMenu.Item>
        </ContextMenu.Content>
        <ContextMenu.Trigger>
            <InputGroup.Root class={className}>
                <InputGroup.Input {id} bind:value {placeholder} aria-invalid={Boolean(error)} />
                <InputGroup.Addon align="inline-end">
                    <InputGroup.Button
                        onclick={handlePaste}
                        variant="ghost"
                        size="icon-sm"
                        title="Paste"
                        aria-label="Paste"
                    >
                        <Clipboard />
                    </InputGroup.Button>
                    {#if showClear}
                        <InputGroup.Button
                            onclick={handleClear}
                            variant="ghost"
                            size="icon-sm"
                            title="Clear"
                            aria-label="Clear"
                        >
                            <X />
                        </InputGroup.Button>
                    {/if}
                </InputGroup.Addon>
            </InputGroup.Root>
        </ContextMenu.Trigger>
    </ContextMenu.Root>
    {#if error}
        <Alert.Root variant="destructive">
            <AlertCircle />
            <Alert.Title>Invalid input</Alert.Title>
            <Alert.Description>{error}</Alert.Description>
        </Alert.Root>
    {/if}
</div>
