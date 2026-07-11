import type { PipelineDefinition } from './index';
import type { CutAndRunSettings } from '$lib/types';

export const cutandrunDefinition: PipelineDefinition = {
  id: 'cutandrun',
  repo: 'nf-core/cutandrun',
  label: 'CUT&RUN',
  shortLabel: 'CUT&RUN',
  description: 'CUT&RUN / CUT&Tag peak calling with spike-in normalisation and IgG controls.',
  defaultVersion: '3.2.2',
  hpcProjectsRoot: '/hpcfs/users/a1659073/GingerIsland/projects',
  icon: 'Activity',
  accent: 'from-emerald-500/20 to-teal-500/10'
};

export const defaultCutAndRunSettings: CutAndRunSettings = {
  peakCaller: 'seacr',
  normalisationMode: 'Spikein',
  useControl: true,
  blacklist: null,
  effectiveGenomeSize: null,
  spikeinFasta: null
};

export const cutandrunOptions = {
  peakCaller: [
    { value: 'seacr', label: 'SEACR' },
    { value: 'macs2', label: 'MACS2' },
    { value: 'seacr,macs2', label: 'SEACR + MACS2' }
  ],
  normalisationMode: [
    { value: 'Spikein', label: 'Spike-in (recommended)' },
    { value: 'RPKM', label: 'RPKM' },
    { value: 'CPM', label: 'CPM' },
    { value: 'BPM', label: 'BPM' },
    { value: 'None', label: 'None' }
  ]
};
