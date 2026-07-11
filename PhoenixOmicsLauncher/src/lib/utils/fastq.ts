// Client-side FASTQ naming helpers. The authoritative scan happens in Rust, but
// these keep naming logic testable and let the UI validate names instantly.

const R1_PATTERNS: { re: RegExp; convention: string }[] = [
  { re: /^(.*?)[._]R1(?:[._].*)?\.(?:fastq|fq)\.gz$/i, convention: 'sample_R1.fastq.gz' },
  { re: /^(.*?)[._]R1(?:[._].*)?\.(?:fastq|fq)$/i, convention: 'sample_R1.fastq' },
  { re: /^(.*?)_1\.(?:fastq|fq)\.gz$/i, convention: 'sample_1.fq.gz' },
  { re: /^(.*?)_1\.(?:fastq|fq)$/i, convention: 'sample_1.fq' }
];

export interface ParsedRead {
  sample: string;
  read: 1 | 2;
  convention: string;
}

/** Parse a FASTQ filename into a sample name + read number, or null if not R1/R2. */
export function parseFastqName(filename: string): ParsedRead | null {
  for (const { re, convention } of R1_PATTERNS) {
    const m = filename.match(re);
    if (m) return { sample: cleanSample(m[1]), read: 1, convention };
  }
  const r2 = filename.match(/^(.*?)([._]R2(?:[._].*)?|_2)\.(?:fastq|fq)(?:\.gz)?$/i);
  if (r2) return { sample: cleanSample(r2[1]), read: 2, convention: 'R2 mate' };
  return null;
}

function cleanSample(s: string): string {
  return s.replace(/[._](L\d{3})$/i, '').replace(/[._]+$/, '');
}

/** Given an R1 filename, predict its R2 mate name. */
export function predictMate(r1: string): string | null {
  if (/[._]R1(?=[._]|\.)/i.test(r1)) return r1.replace(/([._])R1/i, '$1R2');
  if (/_1\.(fastq|fq)(\.gz)?$/i.test(r1)) return r1.replace(/_1\.(fastq|fq)/i, '_2.$1');
  return null;
}
