<script lang="ts">
    import * as ContextMenu from "$lib/components/ui/context-menu/index.js";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";

    async function handleCut() {
        document.execCommand("cut");
    }

    async function handleCopy() {
        document.execCommand("copy");
    }

    async function handlePaste() {
        document.execCommand("insertText", false, await readText());
    }

    function handleSelectAll() {
        document.execCommand("selectAll");
    }
</script>

<ContextMenu.Content class="w-52" onOpenAutoFocus={(e) => e.preventDefault()}>
    <ContextMenu.Item onclick={handleCut}>
        Cut
        <ContextMenu.Shortcut>Ctrl+X</ContextMenu.Shortcut>
    </ContextMenu.Item>
    <ContextMenu.Item onclick={handleCopy}>
        Copy
        <ContextMenu.Shortcut>Ctrl+C</ContextMenu.Shortcut>
    </ContextMenu.Item>
    <ContextMenu.Item onclick={handlePaste}>
        Paste
        <ContextMenu.Shortcut>Ctrl+V</ContextMenu.Shortcut>
    </ContextMenu.Item>
    <ContextMenu.Separator />
    <ContextMenu.Item onclick={handleSelectAll}>
        Select All
        <ContextMenu.Shortcut>Ctrl+A</ContextMenu.Shortcut>
    </ContextMenu.Item>
</ContextMenu.Content>
