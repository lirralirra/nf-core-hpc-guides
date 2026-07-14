/** @param {string[]} lines @param {'preparation' | 'verification'} [phase] */
export function diagnoseEnvironment(lines, phase = 'preparation') {
  const text = lines.join('\n').toLowerCase();
  if (/quota|no space left|disk full|exceeded.*storage/.test(text)) {
    return {
      title: 'Phoenix storage is unavailable',
      action: 'Check your Phoenix quota or contact Phoenix support. The app will not delete files automatically.'
    };
  }
  if (/permission denied|operation not permitted|access denied/.test(text)) {
    return {
      title: 'Phoenix permissions blocked preparation',
      action: 'Send the diagnostic report to your lab maintainer or Phoenix support. Do not change folder permissions unless they advise it.'
    };
  }
  if (/command not found|module.*not found|apptainer.*not (found|available)|nextflow.*not (found|available)/.test(text)) {
    return {
      title: 'A required runtime is unavailable',
      action: 'Run Check environment. If it remains unavailable, send the diagnostic report to your lab maintainer.'
    };
  }
  if (/curl|timed out|connection reset|temporary failure|could not resolve|download.*fail|http.*(403|404|500|502|503)|tls|ssl/.test(text)) {
    return {
      title: 'The offline pipeline download did not complete',
      action: 'Select Prepare & verify pipeline again. If the same issue returns, send the diagnostic report to your lab maintainer.'
    };
  }
  return {
    title: `Pipeline ${phase} stopped`,
    action: 'Send the diagnostic report to your lab maintainer. No project inputs or results were changed.'
  };
}

/** @param {string} line */
function redact(line) {
  return line
    .replace(/(https?:\/\/)[^\s/@]+:[^\s/@]+@/gi, '$1[credentials]@')
    .replace(/\b(token|password|secret|authorization)\s*[=:]\s*\S+/gi, '$1=[redacted]');
}

/**
 * @param {{ userId: string, pipeline: string, version: string, state: string, components: Array<{ label: string, state: string, message: string }>, path: string, lines: string[] }} input
 */
export function environmentSupportReport(input) {
  const recent = input.lines.slice(-80).map(redact);
  return [
    'Ginger Island diagnostic report',
    `Created: ${new Date().toISOString()}`,
    `Phoenix account: ${input.userId}`,
    `Pipeline: ${input.pipeline} ${input.version}`,
    `State: ${input.state}`,
    `Log: ${input.path}`,
    '',
    'Components:',
    ...input.components.map((component) => `- ${component.label}: ${component.state} - ${component.message}`),
    '',
    'Recent pipeline log:',
    ...(recent.length ? recent : ['(no log output)'])
  ].join('\n');
}
