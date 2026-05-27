<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import * as Sheet from "$lib/components/ui/sheet/index.js";
    import { FolderOpen } from "@lucide/svelte";
    import ArchiveSelect from "./ArchiveSelect.svelte";

    interface Props {
        archivePath: string;
        open: boolean;
        onSelect: (path: string) => void;
    }

    let { archivePath, open = $bindable(false), onSelect }: Props = $props();

    let selectedPath = $state("");

    function handleSelect() {
        if (selectedPath) {
            onSelect(selectedPath);
        }
        open = false;
    }

    function handleCancel() {
        selectedPath = "";
    }
</script>

<Sheet.Root bind:open>
    <Sheet.Content side="bottom" class="h-[95vh] gap-0" showCloseButton={false}>
        <div class="flex min-h-0 flex-1 flex-col">
            <Sheet.Header>
                <Sheet.Title class="flex items-center gap-2">
                    <FolderOpen class="size-4" />
                    Select Directory
                </Sheet.Title>
                <Sheet.Description>
                    Choose a directory from the archive for PATH configuration
                </Sheet.Description>
            </Sheet.Header>

            <div class="h-full min-h-0 flex-1 px-4">
                <ArchiveSelect
                    path={archivePath}
                    filterOptions={[
                        {
                            name: "Folders",
                            icon: FolderOpen,
                            folderOnly: true,
                            filterExtensions: [],
                        },
                    ]}
                    selectExtensions={["#"]}
                    bind:selectedPath
                />
            </div>

            <div class="p-4">
                <div class="flex justify-between gap-2">
                    <Button variant="outline" onclick={handleCancel}>Cancel</Button>
                    <Button disabled={!selectedPath} onclick={handleSelect}>Select</Button>
                </div>
            </div>
        </div>
    </Sheet.Content>
</Sheet.Root>
