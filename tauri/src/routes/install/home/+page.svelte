<script lang="ts">
    import { goto } from "$app/navigation";
    import { Button } from "$lib/components/ui/button";
    import * as Card from "$lib/components/ui/card/index.js";
    import { Input } from "$lib/components/ui/input";
    import {
        ChevronRight,
        Clipboard,
        File,
        FolderOpen,
        X,
    } from "@lucide/svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import { readText } from "@tauri-apps/plugin-clipboard-manager";
    import { commands } from "$lib/bindings";
    import { installState } from "$lib/stores/install";

    let input = $state("");
    let inputError = $state(false);

    const canContinue = $derived(Boolean(input));

    async function handlePaste() {
        const text = await readText();
        if (text) {
            input = text;
            inputError = false;
        }
    }

    function handleClear() {
        input = "";
        inputError = false;
    }

    async function selectFolder() {
        const selected = await open({
            multiple: false,
            directory: true,
        });
        if (selected) {
            input = selected;
            inputError = false;
        }
    }

    async function selectFile() {
        const selected = await open({
            multiple: false,
            directory: false,
            filters: [{ name: "All Files", extensions: ["*"] }],
        });
        if (selected) {
            input = selected;
            inputError = false;
        }
    }

    async function handleContinue() {
        inputError = false;

        if (!input) {
            inputError = true;
            return;
        }

        try {
            const result = await commands.moderator(input.trim());
            const matched = result.matched_porters[0];

            if (!matched) {
                inputError = true;
                return;
            }

            installState.set({
                porterIdentifier: matched.metadata.identifier,
                entryInput: result.entry_input,
                metadata: matched.metadata,
                entries: matched.entries,
                selectResults: matched.select_results,
            });

            if (matched.requires_file_viewer) {
                goto("/install/preview");
                return;
            }

            goto("/install/config");
        } catch (error) {
            console.error(error);
            inputError = true;
        }
    }
</script>

<div
    class="flex h-full flex-col items-center justify-center overflow-y-auto p-8"
>
    <div class="flex w-full max-w-4xl flex-col gap-6">
        <Card.Root>
            <Card.Header class="space-y-2 pb-6">
                <Card.Title class="text-2xl font-bold"
                    >Install Application</Card.Title
                >
                <p class="text-muted-foreground text-sm">
                    Provide an input source to automatically detect and install
                </p>
            </Card.Header>
            <Card.Content>
                <div class="flex flex-col gap-6">
                    <div class="flex flex-col gap-3">
                        <div class="flex gap-2">
                            <Input
                                bind:value={input}
                                placeholder="Enter a file or folder path"
                                class="h-12 flex-1 text-base"
                                data-invalid={inputError}
                            />
                            <Button
                                onclick={handlePaste}
                                variant="outline"
                                class="h-12 px-3"
                                title="Paste"
                            >
                                <Clipboard class="size-4" />
                            </Button>
                            <Button
                                onclick={handleClear}
                                variant="outline"
                                class="h-12 px-3"
                                title="Clear"
                            >
                                <X class="size-4" />
                            </Button>
                        </div>
                        <div class="flex gap-3">
                            <Button
                                onclick={selectFile}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                            >
                                <File class="size-4" />
                                Browse Files
                            </Button>
                            <Button
                                onclick={selectFolder}
                                variant="outline"
                                class="h-11 flex-1 gap-2"
                            >
                                <FolderOpen class="size-4" />
                                Browse Folders
                            </Button>
                        </div>
                    </div>

                    <div class="flex justify-end pt-2">
                        <Button
                            onclick={handleContinue}
                            disabled={!canContinue}
                            class="h-11 gap-2 px-8 text-base"
                            size="lg"
                        >
                            Continue
                            <ChevronRight class="size-5" />
                        </Button>
                    </div>
                </div>
            </Card.Content>
        </Card.Root>
    </div>
</div>
