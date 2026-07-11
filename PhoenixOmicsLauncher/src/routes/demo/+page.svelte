<script lang="ts">
  import { Badge, Button } from '$lib/components/ui';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import { goto } from '$app/navigation';
  import { ArrowLeft, FileBarChart, FlaskConical, PlayCircle, TableProperties } from 'lucide-svelte';
</script>

<PageHeader title="Demo project" subtitle="A read-only tour of a prepared RNA-seq analysis. No files or Phoenix jobs are changed.">
  <Badge variant="secondary">Read only</Badge>
</PageHeader>

<div class="demo-page">
  <section class="demo-hero">
    <div class="demo-icon"><FlaskConical class="h-6 w-6" /></div>
    <div><span>Example workspace</span><h2>Oat oil RNA-seq</h2><p>24 samples · nf-core/rnaseq · reference and sample metadata confirmed</p></div>
    <Badge variant="success">Completed</Badge>
  </section>
  <div class="demo-grid">
    <button type="button"><TableProperties class="h-4 w-4" /><span><strong>Sample sheet</strong><small>Control and oil treatment across five timepoints</small></span></button>
    <button type="button"><PlayCircle class="h-4 w-4" /><span><strong>Run history</strong><small>Initial run, one resumed resource adjustment</small></span></button>
    <button type="button"><FileBarChart class="h-4 w-4" /><span><strong>Results</strong><small>MultiQC, counts and project report</small></span></button>
  </div>
  <Button variant="outline" onclick={() => goto('/projects')}><ArrowLeft class="h-4 w-4" /> Back to projects</Button>
</div>

<style>
  .demo-page { max-width: 860px; } .demo-hero { display: grid; grid-template-columns: 3.5rem minmax(0, 1fr) auto; align-items: center; gap: 1rem; border-left: 4px solid #8aa960; background: #f7faf0; padding: 1.25rem; } .demo-icon { display: grid; height: 3.5rem; width: 3.5rem; place-items: center; border-radius: 5px; background: #e5efd3; color: #527c31; } .demo-hero span { color: #527c31; font-size: .68rem; font-weight: 850; letter-spacing: .1em; text-transform: uppercase; } .demo-hero h2 { margin-top: .18rem; color: #23422d; font-size: 1.25rem; font-weight: 780; } .demo-hero p { margin-top: .25rem; color: #62756a; font-size: .78rem; } .demo-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: .75rem; margin: 1rem 0 1.25rem; } .demo-grid button { display: flex; min-height: 8rem; align-items: flex-start; gap: .65rem; border: 1px solid #d8e5e6; border-radius: 5px; background: #fff; padding: 1rem; color: #367db0; text-align: left; } .demo-grid strong, .demo-grid small { display: block; } .demo-grid strong { color: #153449; font-size: .82rem; } .demo-grid small { margin-top: .35rem; color: #6d8086; font-size: .72rem; line-height: 1.5; } @media (max-width: 700px) { .demo-hero { grid-template-columns: 3.5rem 1fr; } .demo-hero :global(.badge) { grid-column: 2; justify-self: start; } .demo-grid { grid-template-columns: 1fr; } }
</style>
