/**
 * Whether typed search text appears in any of the given texts, ignoring case. Empty text
 * matches everything, so a cleared search shows the full list.
 * @param query what the person typed
 * @param texts the names and titles one item can be found by; missing ones are skipped
 * @returns true when the item belongs in the results
 */
export function matchesQuery(query: string, texts: (string | null | undefined)[]): boolean {
  const needle = query.trim().toLowerCase();
  if (!needle) return true;
  return texts.some((text) => text?.toLowerCase().includes(needle));
}
