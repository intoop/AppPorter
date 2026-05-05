<script lang="ts">
    import Home from "$lib/components/operation/Home.svelte";
    import * as Card from "$lib/components/ui/card/index.js";
</script>

<div class="flex h-full flex-col items-center justify-center overflow-y-auto p-8">
    <div class="flex w-full max-w-4xl flex-col gap-6">
        <Card.Root>
            <Card.Header class="space-y-2 pb-6">
                <Card.Title class="text-2xl font-bold">Install Application</Card.Title>
                <p class="text-muted-foreground text-sm">
                    Provide an input source to automatically detect and install
                </p>
            </Card.Header>
            <Card.Content>
                <Home />
            </Card.Content>
        </Card.Root>
    </div>
</div>
