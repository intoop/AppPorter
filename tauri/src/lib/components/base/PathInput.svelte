<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import ComplexInput from "$lib/components/base/ComplexInput.svelte";
    import { File, FolderOpen } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";

    interface Props {
        value?: string;
        error?: string;
        placeholder?: string;
    }

    let {
        value = $bindable(""),
        error = $bindable(""),
        placeholder = "Enter a file or folder path",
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

<div class="flex flex-col gap-2">
    <ComplexInput bind:value bind:error {placeholder} />
    <div class="flex gap-2">
        <Button onclick={selectFile} variant="outline" class="h-10 flex-1">
            <File />
            Browse Files
        </Button>
        <Button onclick={selectFolder} variant="outline" class="h-10 flex-1">
            <FolderOpen />
            Browse Folders
        </Button>
    </div>
</div>
