import test from 'node:test';
import assert from 'node:assert/strict';
import { operationPresentation } from './operationPresentation.js';

test('environment lifecycle has explicit object names and consistent tones', () => {
  assert.deepEqual(operationPresentation('environmentCheck', 'action'), {
    label: 'Check environment', variant: 'action', busy: false, complete: false
  });
  assert.equal(operationPresentation('environmentCheck', 'working').label, 'Checking environment');
  assert.equal(operationPresentation('environmentCheck', 'working').variant, 'warning');
  assert.equal(operationPresentation('environmentCheck', 'done').label, 'Environment ready');
  assert.equal(operationPresentation('environmentCheck', 'done').variant, 'success');
});

test('pipeline preparation and verification form one clear lifecycle', () => {
  assert.equal(operationPresentation('pipelinePrepare', 'action').label, 'Prepare & verify pipeline');
  assert.equal(operationPresentation('pipelinePrepare', 'working').label, 'Preparing pipeline');
  assert.equal(operationPresentation('pipelinePrepare', 'done').label, 'Pipeline ready');
});
