<script lang="ts">
  import { goto } from '$app/navigation';
  import { Badge, Button } from '$lib/components/ui';
  import { app } from '$lib/stores/project.svelte';
  import { getPipeline } from '$lib/pipelines';
  import type { ProjectRecord } from '$lib/types';
  import { projectProgress } from '$lib/domain/projectWorkflow.js';
  import { ArrowRight, FolderKanban, FlaskConical, Plus } from 'lucide-svelte';

  const recent = $derived(
    [...app.projects]
      .filter((record) => Boolean(record.definition.name || record.scan || record.hpcPrepared))
      .sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))
      .slice(0, 6)
  );

  function newProject() {
    app.createProject();
    goto('/?new=1');
  }

  function openRecord(record: ProjectRecord) {
    app.selectProject(record.id);
    goto(projectProgress(record).route);
  }

  function projectState(record: ProjectRecord) {
    return projectProgress(record);
  }

  function sampleCount(record: ProjectRecord) {
    return record.definition.sampleSheet.length || record.scan?.samples.length || 0;
  }
</script>

<main class="home-shell">
  <section class="home-heading">
    <div class="home-title">
      <span>Workspace</span>
      <h1>Recent projects</h1>
    </div>
    <div class="home-actions">
      <Button size="lg" variant="action" onclick={newProject}><Plus class="h-4 w-4" />New project</Button>
      <Button size="lg" variant="outline" onclick={() => goto('/projects/all')}><FolderKanban class="h-4 w-4" />All projects</Button>
    </div>
  </section>

  <section class="recent-section" aria-label="Recent projects">
    {#if recent.length}
      <div class="recent-grid">
        {#each recent as record}
          {@const pipeline = getPipeline(record.definition.pipeline)}
          {@const state = projectState(record)}
          <button class="project-card" type="button" onclick={() => openRecord(record)}>
            <span class="project-main"><strong>{record.definition.name || 'Untitled project'}</strong><small>{pipeline.shortLabel} · {record.definition.pipelineVersion}</small></span>
            <span class="project-facts">{sampleCount(record)} samples</span>
            <Badge variant={state.tone}>{state.label}</Badge>
            <span class="project-updated">{new Date(record.updatedAt).toLocaleDateString()}</span>
            <span class="continue-link">Open <ArrowRight class="h-4 w-4" /></span>
          </button>
        {/each}
      </div>
    {:else}
      <div class="recent-empty">
        <strong>No projects yet</strong>
        <span>Create a project to begin.</span>
        <Button variant="action" onclick={newProject}><Plus class="h-4 w-4" />New project</Button>
      </div>
    {/if}
  </section>

  <a class="demo-link" href="/demo"><FlaskConical class="h-4 w-4" /><span><strong>Demo project</strong><small>Read only</small></span></a>
</main>

<style>
  .home-shell { width: min(1120px, 100%); margin: 0 auto; }
  .home-heading { display: flex; min-height: 7.5rem; align-items: end; justify-content: space-between; gap: 2rem; border-top: 1px solid hsl(var(--border)); border-bottom: 1px solid hsl(var(--border)); background: #edf2f0; padding: 1.5rem 1.25rem; }
  .home-heading > div:first-child > span { color: hsl(var(--primary)); font-size: .76rem; font-weight: 500; text-transform: uppercase; }
  h1 { margin-top: .3rem; color: hsl(var(--foreground)); font-size: 2rem; font-weight: 600; letter-spacing: 0; }
  .home-actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: .7rem; }
  .recent-section { padding-top: 1.35rem; }
  .recent-grid { overflow: hidden; border: 1px solid hsl(var(--border)); border-radius: 6px; background: hsl(var(--card)); box-shadow: 0 2px 8px rgb(38 75 79 / .035); }
  .project-card { display: grid; width: 100%; grid-template-columns: minmax(220px, 1fr) 100px auto 100px 92px; align-items: center; gap: 1rem; border-top: 1px solid hsl(var(--border) / .7); padding: 1rem 1.1rem; text-align: left; transition: background .16s ease, box-shadow .16s ease; }
  .project-card:first-child { border-top: 0; } .project-card:hover { background: hsl(var(--accent) / .55); }
  .project-main strong, .project-main small { display: block; } .project-main strong { overflow-wrap: anywhere; color: hsl(var(--foreground)); font-size: .96rem; font-weight: 500; } .project-main small { margin-top: .18rem; color: hsl(var(--muted-foreground)); font-size: .76rem; }
  .project-facts, .project-updated { color: #74878c; font-size: .82rem; }
  .continue-link { display: inline-flex; align-items: center; justify-content: flex-end; gap: .35rem; color: hsl(var(--primary)); font-size: .84rem; font-weight: 500; }
  .recent-empty { display: flex; min-height: 15rem; flex-direction: column; align-items: center; justify-content: center; border: 1px dashed #b8ced0; background: #f7fbfa; color: #71878c; }
  .recent-empty strong { color: hsl(var(--foreground)); font-weight: 500; } .recent-empty > span { margin: .25rem 0 1rem; font-size: .86rem; }
  .demo-link { display: inline-flex; align-items: center; gap: .55rem; margin-top: 1.15rem; color: #58737a; }
  .demo-link strong, .demo-link small { display: block; } .demo-link strong { font-size: .78rem; font-weight: 500; } .demo-link small { color: #84959a; font-size: .7rem; }
  @media (max-width: 760px) { .home-heading { min-height: 10rem; align-items: flex-start; flex-direction: column; justify-content: flex-end; } .home-actions { justify-content: flex-start; } .project-card { grid-template-columns: minmax(0, 1fr) auto auto; } .project-facts, .project-updated { display: none; } }
</style>
