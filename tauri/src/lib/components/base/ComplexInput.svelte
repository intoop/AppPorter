<script lang="ts">
    import * as Alert from "$lib/components/ui/alert/index.js";
    import * as InputGroup from "$lib/components/ui/input-group";
    import { AlertCircle, Clipboard, X } from "@lucide/svelte";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";
    import * as ContextMenu from "$lib/components/ui/context-menu/index.js";

    interface Props {
        value?: string;
        error?: string;
        placeholder?: string;
    }

    let { value = $bindable(""), error = $bindable(""), placeholder = "" }: Props = $props();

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

<div class="flex flex-col gap-3">
    <ContextMenu.Root>
        <ContextMenu.Content class="w-52" onOpenAutoFocus={(e) => e.preventDefault()}>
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
            <InputGroup.Root class="h-12">
                <InputGroup.Input
                    bind:value
                    {placeholder}
                    class="text-base"
                    aria-invalid={Boolean(error)}
                />
                <InputGroup.Addon align="inline-end">
                    <InputGroup.Button
                        onclick={handlePaste}
                        variant="ghost"
                        size="icon-sm"
                        title="Paste"
                        aria-label="Paste"
                    >
                        <Clipboard class="size-4" />
                    </InputGroup.Button>
                    <InputGroup.Button
                        onclick={handleClear}
                        variant="ghost"
                        size="icon-sm"
                        title="Clear"
                        aria-label="Clear"
                    >
                        <X class="size-4" />
                    </InputGroup.Button>
                </InputGroup.Addon>
            </InputGroup.Root>
        </ContextMenu.Trigger>
    </ContextMenu.Root>
    {#if error}
        <Alert.Root variant="destructive">
            <AlertCircle class="size-4" />
            <Alert.Title>Invalid input</Alert.Title>
            <Alert.Description>{error}</Alert.Description>
        </Alert.Root>
    {/if}
</div>
