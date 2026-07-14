<script lang="ts">
  import { cn } from '$lib/utils';
  let { lines = [], class: className = '' }: { lines?: string[]; class?: string } = $props();
  let el: HTMLDivElement | undefined = $state();
  let stick = $state(true);

  $effect(() => {
    // re-run when lines change; auto-scroll if pinned to bottom
    void lines.length;
    if (stick && el) el.scrollTop = el.scrollHeight;
  });

  function onScroll() {
    if (!el) return;
    stick = el.scrollHeight - el.scrollTop - el.clientHeight < 40;
  }

  function colorFor(line: string): string {
    if (/error|fail|exception|killed|oom/i.test(line)) return 'text-destructive';
    if (/warn/i.test(line)) return 'text-warning';
    if (/\[100%\]|completed|success/i.test(line)) return 'text-success';
    if (/process >|executor >/i.test(line)) return 'text-primary';
    return 'text-muted-foreground';
  }
</script>

<div
  bind:this={el}
  onscroll={onScroll}
  class={cn('h-full overflow-auto rounded-[5px] border border-border bg-[#0b0e14] p-3 font-mono text-[13px] leading-relaxed', className)}
>
  {#if lines.length === 0}
    <div class="text-muted-foreground/60">No log output yet…</div>
  {:else}
    {#each lines as line}
      <div class={cn('whitespace-pre-wrap', colorFor(line))}>{line}</div>
    {/each}
  {/if}
</div>
