import type { FastqSample, SampleMetadata } from '$lib/types';

export function inferSampleMetadata(sample: FastqSample): SampleMetadata {
  const parts = sample.sample.split('_').filter(Boolean);
  const replicateMatch = sample.sample.match(/(?:^|_)rep(?:licate)?[_-]?(\d+)$/i);
  const timepoint = parts.find((p) => /^\d+\s*dap$/i.test(p) || /^\d+DAP$/i.test(p)) ?? '';
  const genotype = parts[0] ?? sample.sample;
  const replicate = replicateMatch?.[1] ?? parts.find((p) => /^rep\d+$/i.test(p))?.replace(/\D/g, '') ?? '';
  const treatmentToken = parts.find((p) => /^(control|mock|treated|oil|drought|salt|heat|cold|aba)$/i.test(p));
  const treatment = treatmentToken
    ? treatmentToken.replace(/^./, (c) => c.toUpperCase())
    : timepoint
      ? 'Oil profile'
      : '';

  return {
    sample: sample.sample,
    genotype,
    treatment,
    timepoint,
    replicate,
    status: timepoint && replicate ? 'included' : 'review'
  };
}

export function metadataStatus(rows: SampleMetadata[]): 'ready' | 'review' {
  return rows.every((r) => r.status === 'included') ? 'ready' : 'review';
}
