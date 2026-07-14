<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    number,
    title,
    id,
    description,
    status,
    tone = 'neutral',
    class: className = '',
    actions,
    children
  }: {
    number: number;
    title: string;
    id?: string;
    description?: string;
    status?: string;
    tone?: 'neutral' | 'ready' | 'attention' | 'primary';
    class?: string;
    actions?: Snippet;
    children: Snippet;
  } = $props();
</script>

<section {id} class={`workflow-section workflow-section-${tone} ${className}`}>
  <header class="workflow-section-header">
    <div class="workflow-section-heading">
      <div class="workflow-section-title"><span>{number}</span><h2>{title}</h2></div>
      {#if description}<code class="workflow-section-description">{description}</code>{/if}
    </div>
    <div class="workflow-section-meta">
      {#if status}<span class="workflow-section-status">{status}</span>{/if}
      {#if actions}{@render actions()}{/if}
    </div>
  </header>
  <div class="workflow-section-body">{@render children()}</div>
</section>
