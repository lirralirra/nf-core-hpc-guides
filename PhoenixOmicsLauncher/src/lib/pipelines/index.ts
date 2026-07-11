// Pipeline registry. Adding a new nf-core pipeline = add one PipelineDefinition here
// plus a settings component; the rest of the app reads from this registry.

import type { PipelineId } from '$lib/types';
import { rnaseqDefinition } from './rnaseq';
import { cutandrunDefinition } from './cutandrun';

export interface PipelineFieldOption {
  value: string;
  label: string;
}

export interface PipelineDefinition {
  id: PipelineId;
  /** nf-core repo, e.g. "nf-core/rnaseq". */
  repo: string;
  label: string;
  shortLabel: string;
  description: string;
  /** Pinned pipeline version used on Phoenix. */
  defaultVersion: string;
  /** Default local project root name on the HPC. */
  hpcProjectsRoot: string;
  icon: string; // lucide-svelte icon name
  accent: string; // tailwind gradient classes for the card
}

export const pipelines: Record<PipelineId, PipelineDefinition> = {
  rnaseq: rnaseqDefinition,
  cutandrun: cutandrunDefinition
};

export const pipelineList: PipelineDefinition[] = Object.values(pipelines);

export function pipelineOptions(): PipelineFieldOption[] {
  return pipelineList.map((pipeline) => ({ value: pipeline.id, label: pipeline.label }));
}

export function getPipeline(id: PipelineId): PipelineDefinition {
  return pipelines[id];
}

export { rnaseqDefinition, cutandrunDefinition };
