import type { PipelineDefinition } from './index';
import type { RnaseqSettings } from '$lib/types';

export const rnaseqDefinition: PipelineDefinition = {
  id: 'rnaseq',
  repo: 'nf-core/rnaseq',
  label: 'RNA-seq',
  shortLabel: 'RNA-seq',
  description: 'Gene/transcript quantification with STAR + Salmon (or Salmon-only) and full QC.',
  defaultVersion: '3.26.0',
  hpcProjectsRoot: '/hpcfs/users/a1659073/GingerIsland/projects',
  icon: 'Dna',
  accent: 'from-indigo-500/20 to-violet-500/10'
};

export const defaultRnaseqSettings: RnaseqSettings = {
  runMode: 'star_salmon',
  strandedness: 'auto',
  gcBias: true,
  saveBam: false,
  saveReference: false,
  trimmer: 'trimgalore'
};

export const rnaseqOptions = {
  runMode: [
    { value: 'star_salmon', label: 'STAR + Salmon (align + quantify)' },
    { value: 'salmon', label: 'Salmon only (fast pseudo-alignment)' }
  ],
  strandedness: [
    { value: 'auto', label: 'Auto-detect (recommended)' },
    { value: 'unstranded', label: 'Unstranded' },
    { value: 'forward', label: 'Forward' },
    { value: 'reverse', label: 'Reverse' }
  ],
  trimmer: [
    { value: 'trimgalore', label: 'Trim Galore' },
    { value: 'fastp', label: 'fastp' }
  ]
};
