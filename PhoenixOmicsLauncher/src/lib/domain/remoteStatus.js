const transientSshPatterns = [
  /connection reset/i,
  /connection closed/i,
  /broken pipe/i,
  /operation timed out/i,
  /connection timed out/i,
  /connection refused/i,
  /connection to .* port 22/i,
  /could not resolve hostname/i,
  /network is unreachable/i,
  /no route to host/i,
  /kex_exchange_identification/i
];

/** @param {unknown} cause */
function errorText(cause) {
  if (typeof cause === 'string') return cause;
  if (cause instanceof Error) return cause.message;
  if (cause && typeof cause === 'object') {
    const value = /** @type {{ message?: unknown, error?: unknown }} */ (cause);
    const fields = [value.message, value.error]
      .filter((field) => typeof field === 'string' && field.trim())
      .map((field) => /** @type {string} */ (field).trim());
    if (fields.length) return fields.join(': ');
    try { return JSON.stringify(cause); } catch { return Object.prototype.toString.call(cause); }
  }
  return String(cause);
}

/** @param {unknown} cause */
export function remoteErrorDetail(cause) {
  return errorText(cause)
    .replace(/^Error:\s*/, '')
    .replace(/^command failed:\s*/i, '')
    .replace(/^io error:\s*/i, '')
    .trim();
}

/** @param {unknown} cause */
export function isTransientSshFailure(cause) {
  const detail = remoteErrorDetail(cause);
  return transientSshPatterns.some((pattern) => pattern.test(detail));
}

/** @param {unknown} cause */
export function reconnectingNotice(cause) {
  return {
    summary: 'Status refresh interrupted. Reconnecting automatically.',
    detail: remoteErrorDetail(cause)
  };
}
