// Central app state (Svelte 5 runes-based store). Holds the in-progress project,
// scan result, SSH selection, and the active job so every page stays in sync.

import type {
  Project, FastqScanResult, SshAlias, SshConnectionStatus, SubmitResult, PipelineId,
  ProjectLifecycle, RunStage, ProjectRecord, RunAttempt, RunAttemptLifecycle,
  RuntimeResources
} from '$lib/types';
import { getPipeline } from '$lib/pipelines';
import { defaultRnaseqSettings } from '$lib/pipelines/rnaseq';
import { defaultCutAndRunSettings } from '$lib/pipelines/cutandrun';
import { slugify } from '$lib/utils';
import { saveProjectManifest } from '$lib/tauri/api';

function emptyProject(pipeline: PipelineId = 'rnaseq'): Project {
  const def = getPipeline(pipeline);
  return {
    name: '',
    pipeline,
    localFastqFolder: '',
    hpcProjectName: '',
    reference: '',
    annotation: '',
    annotationType: 'gtf',
    email: null,
    pipelineVersion: def.defaultVersion,
    settings: pipeline === 'rnaseq'
      ? { pipeline: 'rnaseq', rnaseq: { ...defaultRnaseqSettings } }
      : { pipeline: 'cutandrun', cutandrun: { ...defaultCutAndRunSettings } },
    sampleSheet: [],
    sampleMetadata: []
  };
}

const defaultStages = (): RunStage[] => [
  { id: 'smoke', state: 'pending', reportPath: 'reports/smoke_test_report.md' },
  { id: 'one_sample', state: 'pending', reportPath: 'reports/one_sample_validation_report.md' },
  { id: 'full', state: 'pending', reportPath: 'results/' },
  { id: 'report', state: 'pending', reportPath: 'reports/project_summary.html' }
];

const defaultResources = (): RuntimeResources => ({
  cpus: 1,
  memoryGb: 8,
  timeHours: 72,
  partition: 'batch'
});

function recordId(prefix: 'project' | 'attempt'): string {
  return `${prefix}_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`;
}

function serializableCopy<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function localWorkspaceParent(value: string | null | undefined): string {
  if (!value || value === '~/projects/yyy' || value === '~/projects') return '~/GingerIsland/projects';
  return value;
}

function emptyRecord(pipeline: PipelineId = 'rnaseq'): ProjectRecord {
  const now = new Date().toISOString();
  return {
    id: recordId('project'),
    createdAt: now,
    updatedAt: now,
    definition: emptyProject(pipeline),
    scan: null,
    sampleSheetConfirmed: false,
    referenceConfirmed: false,
    annotationConfirmed: false,
    pipelineSettingsConfirmed: null,
    metadataConfirmed: false,
    localWorkspaceParent: '~/GingerIsland/projects',
    generatedDir: '',
    remoteProjectDir: '',
    hpcPrepared: false,
    attempts: []
  };
}

function normalizeRecord(record: ProjectRecord): ProjectRecord {
  return {
    ...record,
    definition: { ...record.definition, sampleSheet: record.definition.sampleSheet ?? [] },
    localWorkspaceParent: localWorkspaceParent(record.localWorkspaceParent),
    referenceConfirmed: record.referenceConfirmed ?? false,
    annotationConfirmed: record.annotationConfirmed ?? false,
    pipelineSettingsConfirmed: record.pipelineSettingsConfirmed ?? null,
    attempts: record.attempts ?? []
  };
}

function newAttempt(number: number, mode: 'run' | 'resume' = 'run'): RunAttempt {
  return {
    id: recordId('attempt'),
    number,
    mode,
    lifecycle: 'ready',
    job: null,
    stages: defaultStages(),
    resources: defaultResources(),
    startedAt: null,
    finishedAt: null,
    failureMessage: null
  };
}

class AppState {
  projects = $state<ProjectRecord[]>([emptyRecord()]);
  activeProjectId = $state<string>('');
  aliases = $state<SshAlias[]>([]);
  selectedAlias = $state<string | null>(null);
  phoenixUserId = $state('a1234567');
  connection = $state<SshConnectionStatus | null>(null);
  hpcWorkspaceDir = $state<string>('');

  constructor() {
    this.activeProjectId = this.projects[0].id;
    if (typeof localStorage === 'undefined') return;
    try {
      const saved = JSON.parse(localStorage.getItem('ginger-island.projects.v2') ?? 'null');
      if (saved?.projects?.length) {
        this.projects = saved.projects.map(normalizeRecord);
        this.activeProjectId = saved.activeProjectId && saved.projects.some((p: ProjectRecord) => p.id === saved.activeProjectId)
          ? saved.activeProjectId
          : saved.projects[0].id;
        if (saved.hpcWorkspaceDir && saved.hpcWorkspaceDir !== '/hpcfs/users/a1659073/GingerIsland/projects') {
          this.hpcWorkspaceDir = saved.hpcWorkspaceDir;
        }
        if (saved.selectedAlias) this.selectedAlias = saved.selectedAlias;
        if (saved.phoenixUserId && saved.phoenixUserId !== 'a1659073') this.phoenixUserId = saved.phoenixUserId;
        return;
      }

      const legacy = JSON.parse(localStorage.getItem('ginger-island.project') ?? 'null');
      if (legacy?.project) {
        const record = emptyRecord(legacy.project.pipeline ?? 'rnaseq');
        record.definition = { ...record.definition, ...legacy.project };
        record.scan = legacy.scan ?? null;
        record.localWorkspaceParent = localWorkspaceParent(legacy.localWorkspaceParent);
        record.generatedDir = legacy.generatedDir ?? '';
        record.remoteProjectDir = legacy.remoteProjectDir ?? '';
        record.hpcPrepared = Boolean(legacy.hpcPrepared);
        if (record.hpcPrepared || legacy.activeJob) {
          const attempt = newAttempt(1);
          attempt.job = legacy.activeJob ?? null;
          attempt.stages = legacy.runStages ?? defaultStages();
          attempt.lifecycle = legacy.lifecycle === 'running' ? 'running'
            : legacy.lifecycle === 'completed' ? 'completed'
            : legacy.lifecycle === 'failed' ? 'failed'
            : 'ready';
          record.attempts = [attempt];
        }
        this.projects = [record];
        this.activeProjectId = record.id;
        if (legacy.hpcWorkspaceDir && legacy.hpcWorkspaceDir !== '/hpcfs/users/a1659073/GingerIsland/projects') {
          this.hpcWorkspaceDir = legacy.hpcWorkspaceDir;
        }
        this.save();
      }
    } catch { /* ignore a stale local record and start a clean draft */ }
  }

  get activeProject(): ProjectRecord {
    return this.projects.find((record) => record.id === this.activeProjectId) ?? this.projects[0];
  }

  get project(): Project { return this.activeProject.definition; }
  set project(value: Project) { this.activeProject.definition = value; this.touch(); }
  get scan(): FastqScanResult | null { return this.activeProject.scan; }
  set scan(value: FastqScanResult | null) { this.activeProject.scan = value; this.touch(); }
  get remoteProjectDir(): string { return this.activeProject.remoteProjectDir; }
  set remoteProjectDir(value: string) { this.activeProject.remoteProjectDir = value; this.touch(); }
  get generatedDir(): string { return this.activeProject.generatedDir; }
  set generatedDir(value: string) { this.activeProject.generatedDir = value; this.touch(); }
  get hpcPrepared(): boolean { return this.activeProject.hpcPrepared; }
  set hpcPrepared(value: boolean) { this.activeProject.hpcPrepared = value; this.touch(); }
  get latestAttempt(): RunAttempt | null { return this.activeProject.attempts.at(-1) ?? null; }
  get activeJob(): SubmitResult | null { return this.latestAttempt?.job ?? null; }
  set activeJob(value: SubmitResult | null) {
    const attempt = this.ensureAttempt();
    attempt.job = value;
    if (value) attempt.startedAt = value.submittedAt;
    this.touch();
  }
  get runStages(): RunStage[] { return this.latestAttempt?.stages ?? defaultStages(); }
  set runStages(value: RunStage[]) { this.ensureAttempt().stages = value; this.touch(); }
  get lifecycle(): ProjectLifecycle {
    if (!this.project.name) return 'draft';
    const attempt = this.latestAttempt;
    if (!attempt) return this.scan ? 'scanned' : 'draft';
    if (attempt.lifecycle === 'ready') return 'prepared';
    if (attempt.lifecycle === 'completed') return 'completed';
    if (attempt.lifecycle === 'failed' || attempt.lifecycle === 'cancelled') return 'failed';
    return 'running';
  }
  set lifecycle(value: ProjectLifecycle) {
    if (value === 'prepared') this.ensureAttempt().lifecycle = 'ready';
    else if (value === 'running') this.ensureAttempt().lifecycle = 'running';
    else if (value === 'completed') this.ensureAttempt().lifecycle = 'completed';
    else if (value === 'failed') this.ensureAttempt().lifecycle = 'failed';
    this.touch();
  }

  private touch() {
    this.activeProject.updatedAt = new Date().toISOString();
  }

  private ensureAttempt(mode: 'run' | 'resume' = 'run'): RunAttempt {
    const current = this.latestAttempt;
    if (current) return current;
    const attempt = newAttempt(this.activeProject.attempts.length + 1, mode);
    this.activeProject.attempts.push(attempt);
    return attempt;
  }

  save() {
    if (typeof localStorage === 'undefined') return;
    localStorage.setItem('ginger-island.projects.v2', JSON.stringify({
      projects: this.projects,
      activeProjectId: this.activeProjectId,
      hpcWorkspaceDir: this.hpcWorkspaceDir,
      selectedAlias: this.selectedAlias
      ,phoenixUserId: this.phoenixUserId
    }));
    if (this.activeProject.generatedDir) {
      void saveProjectManifest(this.activeProject.generatedDir, serializableCopy(this.activeProject));
    }
  }

  createProject(pipeline: PipelineId = 'rnaseq') {
    const record = emptyRecord(pipeline);
    this.projects.push(record);
    this.activeProjectId = record.id;
    this.save();
    return record;
  }

  selectProject(id: string) {
    if (!this.projects.some((record) => record.id === id)) return;
    this.activeProjectId = id;
    this.save();
  }

  openProject(record: ProjectRecord) {
    const normalized = normalizeRecord(record);
    const index = this.projects.findIndex((project) => project.id === normalized.id);
    if (index >= 0) this.projects[index] = normalized;
    else this.projects.push(normalized);
    this.activeProjectId = normalized.id;
    this.save();
    return normalized;
  }

  duplicateProject(id = this.activeProjectId) {
    const source = this.projects.find((record) => record.id === id);
    if (!source) return null;
    const copy = serializableCopy(source);
    const now = new Date().toISOString();
    copy.id = recordId('project');
    copy.createdAt = now;
    copy.updatedAt = now;
    copy.definition.name = source.definition.name ? `${source.definition.name} v2` : '';
    copy.definition.hpcProjectName = source.definition.hpcProjectName ? `${source.definition.hpcProjectName}-r02` : '';
    copy.generatedDir = '';
    copy.remoteProjectDir = '';
    copy.hpcPrepared = false;
    copy.attempts = [];
    copy.sampleSheetConfirmed = false;
    copy.referenceConfirmed = false;
    copy.annotationConfirmed = false;
    copy.pipelineSettingsConfirmed = null;
    copy.metadataConfirmed = false;
    this.projects.push(copy);
    this.activeProjectId = copy.id;
    this.save();
    return copy;
  }

  startResumeAttempt() {
    const previous = this.latestAttempt;
    if (!previous || !['failed', 'cancelled'].includes(previous.lifecycle)) return null;
    const resumed = newAttempt(this.activeProject.attempts.length + 1, 'resume');
    resumed.resources = { ...previous.resources };
    resumed.stages = serializableCopy(previous.stages);
    this.activeProject.attempts.push(resumed);
    this.save();
    return resumed;
  }

  startRunAttempt() {
    return this.ensureAttempt('run');
  }

  get canResume(): boolean {
    return Boolean(this.hpcPrepared && this.latestAttempt && ['failed', 'cancelled'].includes(this.latestAttempt.lifecycle));
  }

  setPipeline(pipeline: PipelineId) {
    const keep = this.project;
    this.project = {
      ...emptyProject(pipeline),
      name: keep.name,
      localFastqFolder: keep.localFastqFolder,
      hpcProjectName: keep.hpcProjectName,
      reference: keep.reference,
      annotation: keep.annotation,
      email: keep.email
      ,sampleSheet: keep.sampleSheet
      ,sampleMetadata: keep.sampleMetadata
    };
    this.activeProject.pipelineSettingsConfirmed = null;
    this.save();
  }

  /** Full remote project directory: <base>/<slug>.
   *  base = hpcProjectsRoot when it is an absolute path (starts with "/"),
   *  otherwise the SSH-detected working dir + "/" + hpcProjectsRoot. */
  computeRemoteDir(): string {
    const slug = this.project.hpcProjectName || slugify(this.project.name);
    if (this.hpcWorkspaceDir) return `${this.hpcWorkspaceDir.replace(/\/$/, '')}/${slug}`;
    const root = getPipeline(this.project.pipeline).hpcProjectsRoot.replace('{user}', this.phoenixUserId);
    let base: string;
    if (root.startsWith('/')) {
      base = root.replace(/\/$/, '');
    } else {
      if (!this.connection?.remoteWorkingDir) return '';
      base = `${this.connection.remoteWorkingDir.replace(/\/$/, '')}/${root}`;
    }
    return `${base}/${slug}`;
  }

  get canGenerate(): boolean {
    const p = this.project;
    return Boolean(
      p.name &&
      p.localFastqFolder &&
      p.reference &&
      p.annotation &&
      this.scan &&
      this.scan.samples.length > 0 &&
      this.scan.duplicates.length === 0
    );
  }

  get canUpload(): boolean {
    return Boolean(this.generatedDir && this.selectedAlias && this.connection?.ok);
  }

  reset() {
    this.createProject();
  }
}

export const app = new AppState();
