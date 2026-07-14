import test from 'node:test';
import assert from 'node:assert/strict';
import { isTransientSshFailure, reconnectingNotice, remoteErrorDetail } from './remoteStatus.js';

test('recognises transient Phoenix SSH transport failures', () => {
  assert.equal(isTransientSshFailure('command failed: kex_exchange_identification: read: Connection reset by peer'), true);
  assert.equal(isTransientSshFailure('Connection reset by 10.34.33.2 port 22'), true);
  assert.equal(isTransientSshFailure('ssh: connect to host p2 port 22: Operation timed out'), true);
});

test('does not hide real remote command failures as reconnecting', () => {
  assert.equal(isTransientSshFailure('permission denied while creating environment directory'), false);
  assert.equal(isTransientSshFailure('nf-core pipelines download exited with status 1'), false);
});

test('builds concise reconnecting copy and keeps technical details separate', () => {
  const notice = reconnectingNotice('Error: command failed: Connection reset by peer');
  assert.equal(notice.summary, 'Status refresh interrupted. Reconnecting automatically.');
  assert.equal(notice.detail, 'Connection reset by peer');
  assert.equal(remoteErrorDetail('Error: command failed: example'), 'example');
});

test('recognises serialized Tauri transport errors', () => {
  const cause = {
    message: 'command failed: kex_exchange_identification: read: Connection reset by peer'
  };
  assert.equal(isTransientSshFailure(cause), true);
  assert.equal(remoteErrorDetail(cause), 'kex_exchange_identification: read: Connection reset by peer');
});
