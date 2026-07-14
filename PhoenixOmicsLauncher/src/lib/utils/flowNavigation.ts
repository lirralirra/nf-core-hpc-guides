/**
 * Bring the next available workflow action into view after a completed action.
 * The next section is already visible in the page structure; this only makes
 * the hand-off between consecutive tasks feel deliberate.
 */
export function revealNextStep(id: string) {
  if (typeof window === 'undefined') return;
  window.requestAnimationFrame(() => {
    window.setTimeout(() => {
      document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }, 80);
  });
}
