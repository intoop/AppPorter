<script lang="ts">
    import { Badge } from "$lib/components/ui/badge";
    import * as Card from "$lib/components/ui/card/index.js";
    import { getVersion } from "@tauri-apps/api/app";
    import { onMount } from "svelte";

    let version = "";

    onMount(async () => {
        version = await getVersion();
    });
</script>

<div class="flex h-full items-center justify-center">
    <Card.Root>
        <Card.Content>
            <div class="flex flex-col items-center justify-center">
                <img
                    src="/app-porter.svg"
                    class="size-24 pb-1"
                    alt="AppPorter"
                />
                <h1 class="px-6 text-2xl font-semibold whitespace-nowrap">
                    AppPorter
                </h1>
                <p class="pb-2 text-lg">
                    {version ? `v${version}` : "Loading..."}
                </p>
                <a
                    href="https://github.com/AppPorter/AppPorter"
                    target="_blank"
                >
                    <Badge class="flex items-center px-3 py-1 text-base">
                        <span>GitHub</span>
                    </Badge>
                </a>
            </div>
        </Card.Content>
    </Card.Root>
</div>
