<script lang="ts">
  import { goto } from '$app/navigation';
  import { Button, Badge } from '$lib/components/ui';
  import { app } from '$lib/stores/project.svelte';
  import { getPipeline } from '$lib/pipelines';
  import { loadProjectManifest, pickFolder } from '$lib/tauri/api';
  import type { ProjectRecord } from '$lib/types';
  import { ArrowRight, FolderOpen, Loader2, Plus } from 'lucide-svelte';

  let opening = $state(false);
  let error = $state<string | null>(null);
  const projects = $derived(
    [...app.projects]
      .filter((record) => Boolean(record.definition.name || record.scan || record.hpcPrepared))
      .sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))
  );

  function newProject() {
    app.createProject();
    goto('/?new=1');
  }

  function openRecord(record: ProjectRecord) {
    app.selectProject(record.id);
    goto(record.hpcPrepared ? '/monitor' : '/');
  }

  async function openFolder() {
    const folder = await pickFolder('Open Ginger Island project');
    if (!folder) return;
    opening = true; error = null;
    try {
      const record = app.openProject(await loadProjectManifest(folder));
      goto(record.hpcPrepared ? '/monitor' : '/');
    } catch (cause) {
      error = String(cause).replace(/^Error:\s*/, '');
    } finally { opening = false; }
  }

  function projectState(record: ProjectRecord) {
    return record.attempts.at(-1)?.lifecycle ?? (record.scan ? 'inputs reviewed' : 'draft');
  }
</script>

<section class="welcome">
  <div class="welcome-copy"><span>Welcome</span><h1>Ginger Island</h1><p>Open an existing analysis workspace or prepare a new Phoenix project.</p></div>
  <div class="welcome-actions">
    <Button size="lg" onclick={newProject}><Plus class="h-4 w-4" /> New Project</Button>
    <Button size="lg" variant="outline" onclick={openFolder} disabled={opening}>{#if opening}<Loader2 class="h-4 w-4 animate-spin" />{:else}<FolderOpen class="h-4 w-4" />{/if}Open Project</Button>
  </div>
  {#if error}<div class="welcome-error">{error}</div>{/if}
</section>

<section class="recent-projects">
  <div class="section-title"><span>Recent Projects</span><small>{projects.length} available</small></div>
  {#if projects.length}
    <div class="project-list">
      {#each projects as record}
        {@const pipeline = getPipeline(record.definition.pipeline)}
        <button type="button" onclick={() => openRecord(record)}>
          <span class="project-main"><strong>{record.definition.name || 'Untitled project'}</strong><small>{pipeline.shortLabel} · {record.definition.hpcProjectName || 'Draft'}</small></span>
          <Badge variant={projectState(record) === 'running' ? 'success' : projectState(record) === 'failed' ? 'destructive' : 'secondary'}>{projectState(record)}</Badge>
          <span class="updated">{new Date(record.updatedAt).toLocaleDateString()}</span>
          <ArrowRight class="h-4 w-4" />
        </button>
      {/each}
    </div>
  {:else}
    <div class="recent-empty">No recent projects. Create a project or open a Ginger Island workspace folder.</div>
  {/if}
</section>

<style>
  .welcome { max-width: 1180px; border-bottom: 1px solid #d6e3e2; padding: 1.65rem .15rem 1.65rem; }
  .welcome-copy > span { color: #257d7a; font-size: .72rem; font-weight: 850; letter-spacing: .1em; text-transform: uppercase; }
  .welcome h1 { margin-top: .3rem; color: #173a43; font-size: 2.15rem; font-weight: 680; letter-spacing: 0; }
  .welcome p { margin-top: .45rem; color: #687d84; font-size: .98rem; }
  .welcome-actions { display: flex; gap: .7rem; margin-top: 1.2rem; }
  .welcome-error { margin-top: 1rem; border-left: 3px solid #c65b2d; background: #fff6f1; padding: .75rem .9rem; color: #923e1d; font-size: .82rem; }
  .recent-projects { max-width: 1180px; margin-top: 1.65rem; }
  .section-title { display: flex; align-items: center; justify-content: space-between; margin-bottom: .65rem; } .section-title span { color: #294855; font-size: .92rem; font-weight: 680; } .section-title small { color: #7a8d93; font-size: .76rem; }
  .project-list { overflow: hidden; border: 1px solid #c9dad8; border-radius: 6px; background: white; }
  .project-list button { display: grid; width: 100%; grid-template-columns: minmax(0, 1fr) auto 100px 20px; align-items: center; gap: 1rem; border-top: 1px solid #e0e9e8; padding: 1rem 1.05rem; text-align: left; } .project-list button:first-child { border-top: 0; } .project-list button:hover { background: #f1f8f6; }
  .project-main strong, .project-main small { display: block; } .project-main strong { color: #254753; font-size: .92rem; font-weight: 650; } .project-main small { margin-top: .2rem; color: #72868c; font-size: .76rem; }
  .updated { color: #7a8d93; font-size: .76rem; }
  .recent-empty { border: 1px dashed #b8ccd3; background: #f8fbfa; padding: 1.4rem; color: #71858c; font-size: .84rem; }
</style>
