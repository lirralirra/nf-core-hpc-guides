<script lang="ts">
  import { goto } from '$app/navigation';
  import { Button } from '$lib/components/ui';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import InfoTip from '$lib/components/InfoTip.svelte';
  import SshConfig from '$lib/components/SshConfig.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { CheckCircle2, CircleDashed, ExternalLink, KeyRound, Server } from 'lucide-svelte';
</script>

<PageHeader title="Prerequisites" />

<div class="prereq-layout">
  <section class="prereq-checks" aria-label="Prerequisite checks">
    <div class="check-item">
      <div class="check-icon blue"><Server class="h-5 w-5" /></div>
      <div><strong>Phoenix access</strong><span>Your University of Adelaide HPC account is active.</span><a href="https://staff.adelaide.edu.au/research-and-innovation/access-research-infrastructure/hpc-and-digital-infrastructure/phoenix-hpc/" target="_blank" rel="noopener">Phoenix access information <ExternalLink class="h-3 w-3" /></a></div>
    </div>
    <div class="check-item">
      <div class="check-icon green">{#if app.connection?.ok}<CheckCircle2 class="h-5 w-5" />{:else}<KeyRound class="h-5 w-5" />{/if}</div>
      <div><strong>SSH key login</strong><span>Use an existing p1 or p2 entry in your SSH config. No password is stored.</span><small>Test the saved key before creating a project.</small></div>
    </div>
  </section>

  <section class="connection-section">
    <div class="connection-heading"><div><div class="section-kicker">Phoenix connection</div><div class="connection-title"><h3>Test connection</h3><InfoTip text={`Tests key-based login and creates /hpcfs/users/${app.phoenixUserId}/GingerIsland/projects when the connection succeeds.`} /></div></div></div>
    <SshConfig />
  </section>

  <footer class="page-footer-actions">
    <Button variant="outline" onclick={() => goto('/')}>Back</Button>
    <Button onclick={() => goto('/')} disabled={!app.connection?.ok}>Continue to Create Project</Button>
  </footer>
</div>

<style>
  .prereq-layout { display: grid; gap: 1.5rem; }
  .section-kicker { color: #367db0; font-size: .68rem; font-weight: 800; letter-spacing: .11em; text-transform: uppercase; }
  .prereq-checks { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); border: 1px solid #c9dae2; background: white; }
  .check-item { display: grid; grid-template-columns: auto 1fr; gap: .9rem; min-height: 140px; padding: 1.35rem; border-right: 1px solid #d6e3e7; }
  .check-item:last-child { border-right: 0; }
  .check-icon { display: grid; height: 2.4rem; width: 2.4rem; place-items: center; border-radius: 5px; } .check-icon.blue { background: #e7f1f7; color: #367db0; } .check-icon.green { background: #edf8ed; color: #3d9f3c; }
  .check-item strong, .check-item span, .check-item small { display: block; }
  .check-item strong { color: #153449; font-size: .92rem; } .check-item span { margin-top: .3rem; color: hsl(var(--muted-foreground)); font-size: .78rem; line-height: 1.5; } .check-item small { margin-top: .55rem; color: #5e7b69; font-size: .72rem; }
  a { display: inline-flex; align-items: center; gap: .3rem; margin-top: .6rem; color: #367db0; font-size: .75rem; font-weight: 650; }
  .connection-section { border: 1px solid #c9dae2; background: white; padding: 1.5rem; }
  .connection-heading { margin-bottom: 1.4rem; border-bottom: 1px solid #d6e3e7; padding-bottom: 1rem; } .connection-title { display: flex; align-items: center; gap: .5rem; margin-top: .35rem; } .connection-heading h3 { color: #153449; font-size: 1.25rem; }
  .page-footer-actions { display: flex; justify-content: space-between; border-top: 1px solid #c9dae2; padding-top: 1rem; }
  @media (max-width: 760px) { .prereq-checks { grid-template-columns: 1fr; } .check-item { border-right: 0; border-bottom: 1px solid #d6e3e7; } .check-item:last-child { border-bottom: 0; } }
</style>
