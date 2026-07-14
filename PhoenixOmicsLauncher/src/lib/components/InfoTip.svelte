<script lang="ts">
  let { text }: { text: string } = $props();
</script>

<span class="group relative inline-flex align-middle">
  <span class="inline-flex h-5 w-5 cursor-help items-center justify-center rounded-full border border-border bg-white text-[12px] font-medium text-muted-foreground">i</span>
  <span class="pointer-events-none absolute left-1/2 top-8 z-30 hidden w-80 -translate-x-1/2 rounded-md border border-[#254C57] bg-[#173640] px-3 py-2.5 text-[13px] font-normal leading-relaxed text-white shadow-xl group-hover:block">
    {text}
  </span>
</span>
