<script lang="ts">
  import type { Snippet } from 'svelte';
  import { CheckCircle2, Loader2 } from 'lucide-svelte';
  import { Button } from '$lib/components/ui';
  import { operationCopy, operationPresentation } from '$lib/domain/operationPresentation.js';

  type OperationKind = keyof typeof operationCopy;
  type Phase = 'action' | 'working' | 'done';

  let {
    operation,
    phase = 'action',
    disabled = false,
    doneDisabled = true,
    workingLabel,
    class: className = '',
    onclick,
    icon
  }: {
    operation: OperationKind;
    phase?: Phase;
    disabled?: boolean;
    doneDisabled?: boolean;
    workingLabel?: string;
    class?: string;
    onclick?: (event: MouseEvent) => void;
    icon?: Snippet;
  } = $props();

  const presentation = $derived({
    ...operationPresentation(operation, phase),
    label: phase === 'working' && workingLabel ? workingLabel : operationPresentation(operation, phase).label
  });
</script>

<Button
  class={`${className} ${presentation.complete ? 'operation-complete' : ''}`}
  variant={presentation.variant}
  onclick={onclick}
  disabled={disabled || presentation.busy || (presentation.complete && doneDisabled)}
>
  {#if presentation.busy}
    <Loader2 class="h-4 w-4 animate-spin" />
  {:else if presentation.complete}
    <CheckCircle2 class="h-4 w-4" />
  {:else if icon}
    {@render icon()}
  {/if}
  {presentation.label}
</Button>
