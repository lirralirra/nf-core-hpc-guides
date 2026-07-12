<script lang="ts">
  import '../app.css';
  import AppToolbar from '$lib/components/AppToolbar.svelte';
  import type { Snippet } from 'svelte';
  let { children }: { children: Snippet } = $props();
</script>

<div class="flex h-screen flex-col overflow-hidden bg-background text-foreground">
  <AppToolbar />
  <main class="min-h-0 flex-1 overflow-y-auto">
    <div class="mx-auto w-full max-w-[1680px] px-10 py-6 animate-fade-in">
      {@render children()}
    </div>
  </main>
</div>
