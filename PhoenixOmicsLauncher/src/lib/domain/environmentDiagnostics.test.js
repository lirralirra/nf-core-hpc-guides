import test from 'node:test';
import assert from 'node:assert/strict';
import { diagnoseEnvironment, environmentSupportReport } from './environmentDiagnostics.js';

test('preparation diagnostics distinguish user-actionable infrastructure failures', () => {
  assert.equal(diagnoseEnvironment(['No space left on device']).title, 'Phoenix storage is unavailable');
  assert.equal(diagnoseEnvironment(['curl: connection reset']).title, 'The offline pipeline download did not complete');
  assert.equal(diagnoseEnvironment(['Permission denied']).title, 'Phoenix permissions blocked preparation');
  assert.equal(diagnoseEnvironment(['unexpected output'], 'verification').title, 'Pipeline verification stopped');
});

test('support report is compact and redacts obvious credentials', () => {
  const report = environmentSupportReport({
    userId: 'a1', pipeline: 'rnaseq', version: '3.26.0', state: 'failed',
    components: [{ label: 'Pinned pipeline', state: 'failed', message: 'Download stopped' }],
    path: '/safe/log',
    lines: ['token=abc123', 'https://name:password@example.org/file']
  });
  assert.match(report, /Pipeline: rnaseq 3\.26\.0/);
  assert.match(report, /token=\[redacted\]/);
  assert.match(report, /https:\/\/\[credentials\]@example\.org/);
  assert.doesNotMatch(report, /abc123|name:password/);
});
