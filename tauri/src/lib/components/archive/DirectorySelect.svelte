<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import * as Drawer from "$lib/components/ui/drawer/index.js";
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

<Drawer.Root bind:open>
    <Drawer.Content class="h-full">
        <div class="flex h-[95%] flex-col">
            <Drawer.Header>
                <Drawer.Title class="flex items-center gap-2">
                    <FolderOpen class="size-4" />
                    Select Directory
                </Drawer.Title>
                <Drawer.Description>
                    Choose a directory from the archive for PATH configuration
                </Drawer.Description>
            </Drawer.Header>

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
                    <Button variant="outline" onclick={handleCancel}
                        >Cancel</Button
                    >
                    <Button disabled={!selectedPath} onclick={handleSelect}
                        >Select</Button
                    >
                </div>
            </div>
        </div>
    </Drawer.Content>
</Drawer.Root>
