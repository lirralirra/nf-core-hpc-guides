/**
 * Shared copy and visual phases for user-triggered operations.
 * A failed operation returns to its original action label; the surrounding
 * workflow owns the separate `Action required` status and technical detail.
 */
export const operationCopy = {
  environmentCheck: ['Check environment', 'Checking environment', 'Environment ready'],
  pipelinePrepare: ['Prepare & verify pipeline', 'Preparing pipeline', 'Pipeline ready'],
  sshConnect: ['Test SSH & detect account', 'Testing SSH & detecting account', 'Connected'],
  folderScan: ['Scan folder', 'Scanning folder', 'Folder scanned'],
  inputValidate: ['Validate files & generate samplesheet', 'Validating files & generating samplesheet', 'Files validated & samplesheet generated'],
  projectCreate: ['Create local project', 'Creating local project', 'Local project ready'],
  projectUpdate: ['Update local project', 'Updating local project', 'Local project updated'],
  projectUpload: ['Upload to Phoenix', 'Uploading to Phoenix', 'Uploaded to Phoenix'],
  projectCheck: ['Check project', 'Checking project', 'Project ready'],
  projectFix: ['Apply fixes & recheck', 'Applying fixes & rechecking', 'Project ready'],
  pilotRun: ['Run pilot', 'Preparing pilot run', 'Pilot submitted'],
  pilotResume: ['Resume pilot', 'Resuming pilot', 'Pilot resumed'],
  fullRun: ['Run full analysis', 'Preparing full run', 'Full run submitted'],
  fullResume: ['Resume full run', 'Resuming full run', 'Full run resumed'],
  resultsDownload: ['Download selected results', 'Downloading selected results', 'Results downloaded'],
  resultsSync: ['Sync results', 'Syncing results', 'Results synced'],
  reportGenerate: ['Generate report', 'Generating report', 'Report generated']
};

/** @typedef {keyof typeof operationCopy} OperationKind */
/** @typedef {'action' | 'working' | 'done'} OperationPhase */

/**
 * @param {OperationKind} kind
 * @param {OperationPhase} phase
 * @returns {{ label: string, variant: 'action' | 'warning' | 'success', busy: boolean, complete: boolean }}
 */
export function operationPresentation(kind, phase) {
  const copy = operationCopy[kind];
  const index = phase === 'working' ? 1 : phase === 'done' ? 2 : 0;
  return {
    label: copy[index],
    variant: phase === 'working' ? 'warning' : phase === 'done' ? 'success' : 'action',
    busy: phase === 'working',
    complete: phase === 'done'
  };
}
