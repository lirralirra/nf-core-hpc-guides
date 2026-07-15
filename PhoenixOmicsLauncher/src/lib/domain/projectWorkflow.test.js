import test from 'node:test';
import assert from 'node:assert/strict';
import {
  cleanFolderName,
  destinationDraft,
  destinationIsConfirmed,
  environmentKey,
  continuationForChange,
  largestCompleteSample,
  localProjectDir,
  migrateLegacyProjectNames,
  pipelineReviewKey,
  processMaxForks,
  projectProgress,
  pipelineEnvironmentReady,
  workflowCapabilities
} from './projectWorkflow.js';

test('blank legacy drafts receive one consistent default project and run folder name', () => {
  assert.deepEqual(migrateLegacyProjectNames({ name: '', hpcProjectName: '' }), {
    name: 'oat_rnaseq_07092026',
    hpcProjectName: 'oat_rnaseq_07092026'
  });
});

test('project state controls its label and default destination', () => {
  assert.deepEqual(projectProgress({ hpcPrepared: true, attempts: [] }), {
    key: 'ready_to_run', label: 'Ready to run', route: '/monitor', tone: 'success'
  });
  assert.equal(projectProgress({ hpcPrepared: true, attempts: [{ lifecycle: 'completed' }] }).route, '/results');
  assert.equal(projectProgress({ generatedDir: '/local/project', hpcPrepared: false }).label, 'Ready to upload');
  assert.equal(projectProgress({ inputValidationConfirmed: 'inputs', pipelineSettingsConfirmed: 'pipeline' }).label, 'Ready to create');
  assert.equal(projectProgress({ pipelineSettingsConfirmed: 'pipeline' }).label, 'Ready to validate inputs');
  assert.equal(projectProgress({ hpcPrepared: true, attempts: [{ lifecycle: 'failed' }] }).route, '/monitor');
});

test('destination confirmation includes the run folder name', () => {
  const first = destinationDraft({ alias: 'p2', userId: 'a1', parent: '/hpcfs/users/a1/projects', runName: 'oat' });
  const renamed = destinationDraft({ alias: 'p2', userId: 'a1', parent: '/hpcfs/users/a1/projects', runName: 'barley' });
  assert.equal(destinationIsConfirmed(first, first), true);
  assert.equal(destinationIsConfirmed(first, renamed), false);
});

test('destination confirmation is invalidated by SSH identity or parent changes', () => {
  const first = destinationDraft({ alias: 'p2', userId: 'a1', parent: '/hpcfs/users/a1/projects', runName: 'oat' });
  assert.equal(destinationIsConfirmed(first, { ...first, userId: 'a2' }), false);
  assert.equal(destinationIsConfirmed(first, { ...first, parent: '/hpcfs/users/a1/custom', remoteDir: '/hpcfs/users/a1/custom/oat' }), false);
});

test('local folder follows project name rather than HPC run name', () => {
  assert.equal(localProjectDir('~/GingerIsland/projects', 'Clean barley'), '~/GingerIsland/projects/clean_barley');
  assert.equal(cleanFolderName(' Oat / Trial 01 '), 'oat_trial_01');
});

test('pipeline confirmation includes version as well as settings', () => {
  const project = { pipeline: 'rnaseq', pipelineVersion: '3.26.0', settings: { pipeline: 'rnaseq' } };
  assert.notEqual(pipelineReviewKey(project), pipelineReviewKey({ ...project, pipelineVersion: '3.25.0' }));
});

test('environment state is scoped by Phoenix user, pipeline, and pinned version', () => {
  assert.equal(environmentKey('a1659073', 'rnaseq', '3.26.0'), 'a1659073:rnaseq:3.26.0');
  assert.notEqual(environmentKey('a1659073', 'rnaseq', '3.26.0'), environmentKey('a1234567', 'rnaseq', '3.26.0'));
});

test('environment readiness never blocks local project progress or upload', () => {
  const pending = workflowCapabilities({
    projectName: 'oat', localProjectReady: true, sshReady: true,
    pipelineConfirmed: true, destinationConfirmed: true, hpcUploaded: false, environmentState: 'preparing'
  });
  assert.equal(pending.canContinueToInputs, true);
  assert.equal(pending.canUpload, true);
  assert.equal(pending.canOpenRun, false);
  assert.equal(pending.canExecuteRun, false);

  const ready = workflowCapabilities({
    projectName: 'oat', localProjectReady: true, sshReady: true,
    pipelineConfirmed: true, destinationConfirmed: true, hpcUploaded: true, environmentState: 'ready'
  });
  assert.equal(ready.canExecuteRun, true);
  assert.equal(workflowCapabilities({ projectName: 'oat' }).canContinueToInputs, false);
});

test('ready offline bundles are runnable without a generic test-profile run', () => {
  assert.equal(pipelineEnvironmentReady({ state: 'ready' }), true);
  assert.equal(pipelineEnvironmentReady({ state: 'preparing' }), false);
  assert.equal(pipelineEnvironmentReady({ state: 'failed' }), false);
});

test('pilot defaults to the largest complete read pair', () => {
  const selected = largestCompleteSample([
    { sample: 'small', paired: true, fastq1Bytes: 20, fastq2Bytes: 20 },
    { sample: 'incomplete', paired: false, fastq1Bytes: 999 },
    { sample: 'large', paired: true, fastq1Bytes: 80, fastq2Bytes: 70 }
  ]);
  assert.equal(selected?.sample, 'large');
});

test('per-process maxForks uses a 350 GB budget and cap of ten', () => {
  assert.equal(processMaxForks({ memoryGb: 150, cpus: 8 }), 2);
  assert.equal(processMaxForks({ memoryGb: 70, cpus: 8 }), 5);
  assert.equal(processMaxForks({ memoryGb: 10, cpus: 2 }), 10);
});

test('scientific changes restart while runtime changes resume', () => {
  assert.equal(continuationForChange('reference'), 'restart');
  assert.equal(continuationForChange('resources'), 'resume');
  assert.equal(continuationForChange('script'), 'resume');
});
