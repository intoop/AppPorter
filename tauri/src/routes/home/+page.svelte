<script lang="ts">
    import Home from "$lib/features/Home.svelte";
    import * as Card from "$lib/components/ui/card/index.js";
</script>

<div class="flex h-full flex-col items-center justify-center p-8">
    <Card.Root class="w-full max-w-3xl">
        <Card.Header>
            <Card.Title class="text-xl font-bold">Install Application</Card.Title>
            <p class="text-muted-foreground">
                Provide an input source to automatically detect and install
            </p>
        </Card.Header>
        <Card.Content>
            <Home />
        </Card.Content>
    </Card.Root>
</div>
