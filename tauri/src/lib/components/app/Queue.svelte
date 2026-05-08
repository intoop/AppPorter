<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import { Badge } from "$lib/components/ui/badge";
    import {
        activeInstallQueueSessionId,
        installQueue,
        installQueueService,
        type InstallQueueSession,
    } from "$lib/stores/install";
    import {
        Archive,
        Box,
        ChevronDown,
        ChevronUp,
        CircleDot,
        File,
        Folder,
        Globe,
        Package,
        Play,
        Search,
        X,
    } from "@lucide/svelte";

    let expanded = $state(false);

    const sessions = $derived($installQueue);
    const activeSessionId = $derived($activeInstallQueueSessionId);
    const activeSession = $derived(
        sessions.find((session) => session.id === activeSessionId) ?? sessions.at(-1) ?? null,
    );
    const sessionCountLabel = $derived(
        sessions.length === 1 ? "1 session" : `${sessions.length} sessions`,
    );

    function activateSession(id: string) {
        installQueueService.activate(id);
    }

    function removeSession(event: MouseEvent, id: string) {
        event.stopPropagation();
        installQueueService.remove(id);
        if (sessions.length <= 1) {
            expanded = false;
        }
    }

    function toggleExpanded() {
        expanded = !expanded;
    }

    function handleSessionKeydown(event: KeyboardEvent, id: string) {
        if (event.key !== "Enter" && event.key !== " ") {
            return;
        }

        event.preventDefault();
        activateSession(id);
    }

    function getSessionTitle(session: InstallQueueSession) {
        const name = session.metadata.name.trim();
        if (name) {
            return name;
        }

        return session.porterIdentifier;
    }

    function getEntryTypeLabel(session: InstallQueueSession) {
        switch (session.entryInput.type) {
            case "archive":
                return "Archive";
            case "dir":
                return "Folder";
            case "file":
                return "File";
            case "url":
                return "URL";
            case "app_name":
                return "App";
            case "other":
                return "Input";
        }
    }

    function getSourceLabel(session: InstallQueueSession) {
        switch (session.entryInput.type) {
            case "archive":
            case "dir":
            case "file":
                return session.entryInput.path;
            case "url":
                return session.entryInput.url;
            case "app_name":
                return session.entryInput.version
                    ? `${session.entryInput.name} ${session.entryInput.version}`
                    : session.entryInput.name;
            case "other":
                return session.entryInput.value;
        }
    }

    function getCreatedTime(session: InstallQueueSession) {
        return new Intl.DateTimeFormat(undefined, {
            hour: "2-digit",
            minute: "2-digit",
        }).format(session.createdAt);
    }
</script>

<section class="bg-background border-t">
    <div class="flex h-12 items-center gap-3 px-3">
        <div class="bg-muted flex size-8 items-center justify-center rounded-md border">
            <Package class="text-muted-foreground size-4" />
        </div>

        {#if activeSession}
            <button
                type="button"
                class="hover:bg-accent min-w-0 flex-1 rounded-md px-2 py-1 text-left transition-colors"
                onclick={() => activateSession(activeSession.id)}
            >
                <div class="flex min-w-0 items-center gap-2">
                    <span class="truncate text-sm font-medium">{getSessionTitle(activeSession)}</span>
                    <Badge variant="secondary" class="h-5 shrink-0">
                        <CircleDot class="size-3" />
                        Selected
                    </Badge>
                </div>
                <div class="text-muted-foreground truncate text-xs">
                    {getEntryTypeLabel(activeSession)} · {getSourceLabel(activeSession)}
                </div>
            </button>
        {:else}
            <div class="min-w-0 flex-1">
                <div class="text-sm font-medium">No sessions</div>
                <div class="text-muted-foreground text-xs">Detected installs will appear here.</div>
            </div>
        {/if}

        <Badge variant={sessions.length > 0 ? "default" : "outline"} class="h-6 shrink-0">
            {sessionCountLabel}
        </Badge>

        <Button
            variant="outline"
            size="icon"
            class="size-8"
            disabled={sessions.length === 0}
            onclick={toggleExpanded}
            title={expanded ? "Collapse sessions" : "Manage sessions"}
        >
            {#if expanded}
                <ChevronDown class="size-4" />
            {:else}
                <ChevronUp class="size-4" />
            {/if}
        </Button>
    </div>

    {#if expanded && sessions.length > 0}
        <div class="max-h-72 overflow-y-auto border-t p-3">
            <div class="grid gap-2 xl:grid-cols-2">
                {#each sessions as session (session.id)}
                    <div
                        role="button"
                        tabindex="0"
                        class="group hover:bg-accent flex min-w-0 items-center gap-3 rounded-md border p-3 text-left transition-colors data-[active=true]:bg-accent data-[active=true]:border-ring"
                        data-active={session.id === activeSessionId}
                        onclick={() => activateSession(session.id)}
                        onkeydown={(event) => handleSessionKeydown(event, session.id)}
                    >
                        <div
                            class="bg-muted text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-md border"
                        >
                            {#if session.entryInput.type === "archive"}
                                <Archive class="size-5" />
                            {:else if session.entryInput.type === "dir"}
                                <Folder class="size-5" />
                            {:else if session.entryInput.type === "file"}
                                <File class="size-5" />
                            {:else if session.entryInput.type === "url"}
                                <Globe class="size-5" />
                            {:else if session.entryInput.type === "app_name"}
                                <Search class="size-5" />
                            {:else}
                                <Box class="size-5" />
                            {/if}
                        </div>

                        <div class="min-w-0 flex-1">
                            <div class="flex min-w-0 items-center gap-2">
                                <span class="truncate text-sm font-medium">
                                    {getSessionTitle(session)}
                                </span>
                                {#if session.id === activeSessionId}
                                    <Badge variant="secondary" class="h-5 shrink-0">
                                        <Play class="size-3" />
                                        Selected
                                    </Badge>
                                {/if}
                            </div>
                            <div class="text-muted-foreground truncate text-xs">
                                {getSourceLabel(session)}
                            </div>
                            <div class="text-muted-foreground mt-1 flex items-center gap-2 text-xs">
                                <span>{getEntryTypeLabel(session)}</span>
                                <span>·</span>
                                <span>{getCreatedTime(session)}</span>
                                <span>·</span>
                                <span class="truncate">{session.porterIdentifier}</span>
                            </div>
                        </div>

                        <Button
                            variant="ghost"
                            size="icon"
                            class="size-8 shrink-0 opacity-70 group-hover:opacity-100"
                            onclick={(event) => removeSession(event, session.id)}
                            title="Remove session"
                        >
                            <X class="size-4" />
                        </Button>
                    </div>
                {/each}
            </div>
        </div>
    {/if}
</section>
