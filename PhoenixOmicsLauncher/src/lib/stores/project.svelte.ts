// Central app state (Svelte 5 runes-based store). Holds the in-progress project,
// scan result, SSH selection, and the active job so every page stays in sync.

import type {
  Project, FastqScanResult, SshAlias, SshConnectionStatus, SubmitResult, PipelineId,
  ProjectLifecycle, RunStage, ProjectRecord, RunAttempt, RunAttemptLifecycle,
  RuntimeResources, PipelineEnvironment, SharedEnvironmentStatus, NotificationMode
} from '$lib/types';
import { getPipeline } from '$lib/pipelines';
import { defaultRnaseqSettings } from '$lib/pipelines/rnaseq';
import { defaultCutAndRunSettings } from '$lib/pipelines/cutandrun';
import { slugify } from '$lib/utils';
import { saveProjectManifest } from '$lib/tauri/api';
import { DEFAULT_PROJECT_NAME, migrateLegacyProjectNames } from '$lib/domain/projectWorkflow.js';

function emptyProject(pipeline: PipelineId = 'rnaseq'): Project {
  const def = getPipeline(pipeline);
  return {
    name: DEFAULT_PROJECT_NAME,
    pipeline,
    localFastqFolder: '',
    hpcProjectName: DEFAULT_PROJECT_NAME,
    reference: '',
    annotation: '',
    annotationType: 'gtf',
    email: null,
    notificationMode: 'action_and_complete',
    notificationEmailAuto: true,
    pipelineVersion: def.defaultVersion,
    settings: pipeline === 'rnaseq'
      ? { pipeline: 'rnaseq', rnaseq: { ...defaultRnaseqSettings } }
      : { pipeline: 'cutandrun', cutandrun: { ...defaultCutAndRunSettings } },
    sampleSheet: [],
    sampleMetadata: []
  };
}

const defaultStages = (): RunStage[] => [
  { id: 'check', state: 'pending', reportPath: 'reports/project_check.json' },
  { id: 'pilot', state: 'pending', reportPath: 'reports/pilot_validation_report.md' },
  { id: 'full', state: 'pending', reportPath: 'results/' },
  { id: 'report', state: 'pending', reportPath: 'reports/project_summary.html' }
];

const defaultResources = (): RuntimeResources => ({
  cpus: 1,
  memoryGb: 8,
  timeHours: 72,
  partition: 'batch',
  maxRetries: 10,
  concurrentMemoryBudgetGb: 350,
  processForkCap: 10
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
    inputValidationConfirmed: null,
    pipelineSettingsConfirmed: null,
    metadataConfirmed: false,
    hpcDestinationConfirmed: null,
    hpcWorkspaceParent: '',
    localWorkspaceParent: '~/GingerIsland/projects',
    generatedDir: '',
    generatedInputSignature: null,
    generatedPipelineSignature: null,
    remoteProjectDir: '',
    hpcPrepared: false,
    preparedWorkspace: null,
    pilotSample: null,
    attempts: []
  };
}

function normalizeRecord(record: ProjectRecord): ProjectRecord {
  const definition = {
    ...record.definition,
    notificationMode: (record.definition.notificationMode ?? 'action_and_complete') as NotificationMode,
    notificationEmailAuto: record.definition.notificationEmailAuto ?? !record.definition.email,
    sampleSheet: record.definition.sampleSheet ?? []
  };
  if (definition.settings.pipeline === 'cutandrun') {
    definition.settings.cutandrun.deduplicateTargets ??= false;
    definition.settings.cutandrun.normalisationMode ??= 'CPM';
  }
  const names = migrateLegacyProjectNames(definition);
  definition.name = names.name;
  definition.hpcProjectName = names.hpcProjectName;
  const normalizeStages = (stages: RunStage[] | undefined) => {
    const migrated = (stages ?? defaultStages()).map((stage) => ({
      ...stage,
      id: stage.id === ('smoke' as RunStage['id']) ? 'check'
        : stage.id === ('one_sample' as RunStage['id']) ? 'pilot'
        : stage.id
    })) as RunStage[];
    return defaultStages().map((fallback) => migrated.find((stage) => stage.id === fallback.id) ?? fallback);
  };
  return {
    ...record,
    definition,
    localWorkspaceParent: localWorkspaceParent(record.localWorkspaceParent),
    inputValidationConfirmed: record.inputValidationConfirmed ?? null,
    pipelineSettingsConfirmed: record.pipelineSettingsConfirmed ?? null,
    hpcDestinationConfirmed: typeof record.hpcDestinationConfirmed === 'object' ? record.hpcDestinationConfirmed : null,
    hpcWorkspaceParent: record.hpcWorkspaceParent ?? '',
    preparedWorkspace: record.preparedWorkspace ?? null,
    generatedInputSignature: record.generatedInputSignature ?? null,
    generatedPipelineSignature: record.generatedPipelineSignature ?? null,
    pilotSample: record.pilotSample ?? null,
    attempts: (record.attempts ?? []).map((attempt) => ({
      ...attempt,
      resources: { ...defaultResources(), ...attempt.resources },
      stages: normalizeStages(attempt.stages),
      executions: (attempt.executions ?? []).map((execution) => ({
        ...execution,
        stage: execution.stage === ('smoke' as RunStage['id']) ? 'check'
          : execution.stage === ('one_sample' as RunStage['id']) ? 'pilot'
          : execution.stage
      })),
      changes: attempt.changes ?? []
    }))
  };
}

function normalizeEnvironment(environment: PipelineEnvironment): PipelineEnvironment {
  return environment;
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
    failureMessage: null,
    executions: []
    ,changes: []
  };
}

class AppState {
  projects = $state<ProjectRecord[]>([emptyRecord()]);
  activeProjectId = $state<string>('');
  aliases = $state<SshAlias[]>([]);
  selectedAlias = $state<string | null>(null);
  connection = $state<SshConnectionStatus | null>(null);
  sharedEnvironments = $state<SharedEnvironmentStatus[]>([]);
  environments = $state<PipelineEnvironment[]>([]);
  saveError = $state<string | null>(null);
  private manifestSaveQueue: Promise<void> = Promise.resolve();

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
        if (saved.selectedAlias) this.selectedAlias = saved.selectedAlias;
        this.sharedEnvironments = saved.sharedEnvironments ?? [];
        this.environments = (saved.environments ?? []).map(normalizeEnvironment);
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
    try {
      localStorage.setItem('ginger-island.projects.v2', JSON.stringify({
        projects: this.projects,
        activeProjectId: this.activeProjectId,
        selectedAlias: this.selectedAlias
        ,sharedEnvironments: this.sharedEnvironments
        ,environments: this.environments
      }));
      this.saveError = null;
    } catch (cause) {
      this.saveError = `Could not save this project locally: ${String(cause)}`;
    }
    if (this.activeProject.generatedDir) {
      const dir = this.activeProject.generatedDir;
      const snapshot = serializableCopy(this.activeProject);
      this.manifestSaveQueue = this.manifestSaveQueue
        .catch(() => undefined)
        .then(() => saveProjectManifest(dir, snapshot))
        .then(() => { this.saveError = null; })
        .catch((cause) => { this.saveError = `Could not update the project manifest: ${String(cause)}`; });
    }
  }

  createProject(pipeline: PipelineId = 'rnaseq') {
    const record = emptyRecord(pipeline);
    if (this.connection?.ok) {
      record.hpcWorkspaceParent = this.connection.hpcWorkspaceDir ?? '';
      if (this.connection.userId) record.definition.email = `${this.connection.userId}@adelaide.edu.au`;
    }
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
    copy.generatedInputSignature = null;
    copy.generatedPipelineSignature = null;
    copy.remoteProjectDir = '';
    copy.hpcPrepared = false;
    copy.preparedWorkspace = null;
    copy.pilotSample = null;
    copy.attempts = [];
    copy.inputValidationConfirmed = null;
    copy.pipelineSettingsConfirmed = null;
    copy.metadataConfirmed = false;
    copy.hpcDestinationConfirmed = null;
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
    const previous = this.latestAttempt;
    if (!previous || previous.lifecycle === 'ready') return this.ensureAttempt('run');
    if (['queued', 'running', 'stopping'].includes(previous.lifecycle)) return previous;
    const attempt = newAttempt(this.activeProject.attempts.length + 1, 'run');
    attempt.resources = { ...previous.resources };
    attempt.stages = serializableCopy(previous.stages);
    this.activeProject.attempts.push(attempt);
    this.save();
    return attempt;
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
      email: keep.email,
      notificationMode: keep.notificationMode,
      notificationEmailAuto: keep.notificationEmailAuto
      ,sampleSheet: []
      ,sampleMetadata: []
    };
    this.scan = null;
    this.activeProject.inputValidationConfirmed = null;
    this.activeProject.pipelineSettingsConfirmed = null;
    this.activeProject.metadataConfirmed = false;
    this.activeProject.hpcPrepared = false;
    this.activeProject.preparedWorkspace = null;
    this.save();
  }

  applyDetectedAccount(userId: string | null) {
    if (!userId) return;
    if (!this.project.email || this.project.notificationEmailAuto) {
      this.project.email = `${userId}@adelaide.edu.au`;
      this.project.notificationEmailAuto = true;
    }
    this.save();
  }

  /** Full remote project directory based only on the authenticated SSH identity. */
  computeRemoteDir(): string {
    const slug = this.project.hpcProjectName || slugify(this.project.name);
    const base = this.connection?.ok
      ? this.activeProject.hpcWorkspaceParent || this.connection.hpcWorkspaceDir
      : null;
    return base && slug ? `${base.replace(/\/$/, '')}/${slug}` : '';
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

  environment(userId = this.connection?.userId, pipeline = this.project.pipeline, version = this.project.pipelineVersion) {
    if (!userId) return null;
    const key = `${userId}:${pipeline}:${version}`;
    return this.environments.find((item) => item.key === key) ?? null;
  }

  sharedEnvironment(userId = this.connection?.userId) {
    if (!userId) return null;
    return this.sharedEnvironments.find((item) => item.key === userId) ?? null;
  }

  setSharedEnvironment(environment: SharedEnvironmentStatus) {
    const index = this.sharedEnvironments.findIndex((item) => item.key === environment.key);
    if (index >= 0) this.sharedEnvironments[index] = environment;
    else this.sharedEnvironments.push(environment);
    this.save();
  }

  setEnvironment(environment: PipelineEnvironment) {
    environment = normalizeEnvironment(environment);
    const index = this.environments.findIndex((item) => item.key === environment.key);
    if (index >= 0) this.environments[index] = environment;
    else this.environments.push(environment);
    this.save();
  }

  reset() {
    this.createProject();
  }
}

export const app = new AppState();
