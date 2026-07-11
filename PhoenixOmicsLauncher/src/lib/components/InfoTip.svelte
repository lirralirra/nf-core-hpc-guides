<script lang="ts">
  let { text }: { text: string } = $props();
</script>

<span class="group relative inline-flex align-middle">
  <span class="inline-flex h-[18px] w-[18px] cursor-help items-center justify-center rounded-full border border-border bg-white text-[11px] font-bold text-muted-foreground">i</span>
  <span class="pointer-events-none absolute left-1/2 top-7 z-30 hidden w-72 -translate-x-1/2 rounded-md border border-[#254C57] bg-[#173640] px-3 py-2.5 text-xs font-normal leading-relaxed text-white shadow-xl group-hover:block">
    {text}
  </span>
</span>
