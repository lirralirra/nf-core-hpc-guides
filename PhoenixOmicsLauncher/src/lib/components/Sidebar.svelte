<script lang="ts">
  import { goto } from '$app/navigation';
  import { app } from '$lib/stores/project.svelte';
  import { FlaskConical, FolderKanban } from 'lucide-svelte';

  const projects = $derived(
    [...app.projects]
      .filter((record) => Boolean(record.definition.name || record.scan || record.hpcPrepared))
      .sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))
  );

  function open(id: string) {
    app.selectProject(id);
    goto(app.activeProject.hpcPrepared ? '/monitor' : '/');
  }

  function status(record: (typeof app.projects)[number]) {
    return record.attempts.at(-1)?.lifecycle ?? (record.scan ? 'Inputs reviewed' : 'Draft');
  }
</script>

<aside class="project-sidebar">
  <div class="sidebar-title"><FolderKanban class="h-3.5 w-3.5" /> Recent Projects</div>
  <div class="recent-list">
    {#each projects as record}
      <button class:active={record.id === app.activeProjectId} type="button" onclick={() => open(record.id)}>
        <span class="project-dot"></span>
        <span><strong>{record.definition.name || 'Untitled project'}</strong><small>{status(record)}</small></span>
      </button>
    {:else}
      <p>No projects yet</p>
    {/each}
  </div>
  <div class="sidebar-footer">
    <a href="/demo"><FlaskConical class="h-3.5 w-3.5" /><span><strong>Demo project</strong><small>Read only</small></span></a>
  </div>
</aside>

<style>
  .project-sidebar { display: flex; width: 13.5rem; flex: none; flex-direction: column; border-right: 1px solid #c9dae2; background: #f4f8f7; }
  .sidebar-title { display: flex; align-items: center; gap: .45rem; border-bottom: 1px solid #d8e5e6; padding: .9rem 1rem .7rem; color: #617983; font-size: .66rem; font-weight: 850; letter-spacing: .08em; text-transform: uppercase; }
  .recent-list { flex: 1; overflow-y: auto; padding: .55rem; }
  .recent-list button { display: grid; width: 100%; grid-template-columns: 8px minmax(0, 1fr); align-items: center; gap: .55rem; border-radius: 4px; padding: .58rem .55rem; text-align: left; }
  .recent-list button:hover { background: #e8f1ef; } .recent-list button.active { background: #dfecef; }
  .project-dot { height: .42rem; width: .42rem; border: 1px solid #8db3c6; border-radius: 50%; background: white; }
  .recent-list strong, .recent-list small { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .recent-list strong { color: #294855; font-size: .75rem; font-weight: 720; } .recent-list small { margin-top: .12rem; color: #75888e; font-size: .63rem; text-transform: capitalize; }
  .recent-list p { padding: .8rem .55rem; color: #819297; font-size: .7rem; }
  .sidebar-footer { border-top: 1px solid #d8e5e6; padding: .65rem; }
  .sidebar-footer a { display: flex; align-items: center; gap: .55rem; border-radius: 4px; padding: .55rem; color: #496670; } .sidebar-footer a:hover { background: #e8f1ef; }
  .sidebar-footer strong, .sidebar-footer small { display: block; } .sidebar-footer strong { font-size: .7rem; } .sidebar-footer small { margin-top: .08rem; color: #7a8c91; font-size: .61rem; }
  @media (max-width: 760px) { .project-sidebar { display: none; } }
</style>
