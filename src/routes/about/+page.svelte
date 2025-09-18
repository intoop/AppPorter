<script lang="ts">
	import { Badge } from '$lib/components/ui/badge';
	import * as Card from '$lib/components/ui/card/index.js';
</script>

<div class="flex h-full items-center justify-center">
	<Card.Root>
		<Card.Content>
			<div class="flex flex-col items-center justify-center">
				<img src="/app-porter.svg" class="size-24 pb-1" alt="AppPorter" />
				<h1 class="px-6 text-2xl font-semibold whitespace-nowrap">AppPorter</h1>
				<p class="pb-2 text-lg">v0.4.0</p>
				<a href="https://github.com/AppPorter/AppPorter" target="_blank">
					<Badge class="flex items-center px-3 py-1 text-base">
						<span>GitHub</span>
					</Badge>
				</a>
			</div>
		</Card.Content>
	</Card.Root>
</div>
