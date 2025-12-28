<script lang="ts">
    import type { LibraryApp } from "$lib/bindings";
    import { Badge } from "$lib/components/ui/badge";
    import { Button } from "$lib/components/ui/button";
    import { AlertTriangle, Check } from "@lucide/svelte";
    import { createEventDispatcher } from "svelte";

    interface Props {
        item: LibraryApp;
        error: boolean;
        onclick?: (item: Props["item"]) => void;
    }

    const { item, error, onclick }: Props = $props();

    const dispatch = createEventDispatcher<{ click: typeof item }>();

    function getLibraryStatus() {
        if (!error) {
            return {
                icon: Check,
                variant: "default" as const,
                class: "bg-green-500 text-white",
                value: "Installed",
                isValidationError: false,
            };
        } else {
            return {
                icon: AlertTriangle,
                variant: "destructive" as const,
                class: "bg-red-500 hover:bg-red-600 text-white",
                value: "Validation Error",
                isValidationError: true,
            };
        }
    }
</script>

{#if getLibraryStatus().isValidationError}
    <Button
        variant="destructive"
        class={getLibraryStatus().class}
        size="sm"
        onclick={() => {
            if (onclick) onclick(item);
            dispatch("click", item);
        }}
    >
        {@const IconComponent = getLibraryStatus().icon}
        <IconComponent class="size-4" />
        {getLibraryStatus().value}
    </Button>
{:else}
    <Badge
        variant={getLibraryStatus().variant}
        class="{getLibraryStatus().class} flex items-center gap-1 text-xs"
        onclick={() => {
            if (onclick) onclick(item);
            dispatch("click", item);
        }}
    >
        {@const IconComponent = getLibraryStatus().icon}
        <IconComponent class="size-3" />
        {getLibraryStatus().value}
    </Badge>
{/if}
