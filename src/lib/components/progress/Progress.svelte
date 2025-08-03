<script lang="ts">
	import { Progress as ProgressPrimitive } from '$lib/components/ui/progress/index.js';

	interface Props {
		value: number;
		mode: 'determinate' | 'indeterminate';
		status?: string;
		class?: string;
	}

	let { value, mode, status, class: className }: Props = $props();
</script>

<div class="space-y-2">
	{#if status}
		<p class="text-sm">{status}</p>
	{/if}
	<ProgressPrimitive
		value={mode === 'determinate' ? value : undefined}
		max={100}
		class={`h-1.5 ${className || ''}`}
	/>
</div>
