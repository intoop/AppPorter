<script lang="ts">
    import Home from "$lib/features/Home.svelte";
    import * as Card from "$lib/components/ui/card/index.js";
</script>

<div class="flex h-full items-center justify-center p-8">
    <Card.Root class="w-full max-w-2xl">
        <Card.Header>
            <Card.Title class="text-xl font-bold">Install</Card.Title>
        </Card.Header>
        <Card.Content>
            <Home />
        </Card.Content>
    </Card.Root>
</div>
