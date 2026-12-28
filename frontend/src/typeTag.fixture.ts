/** Refuses a test that does not carry exactly one tag: the tags of vitest.config.ts are the types of the tests. */
export function checkTypeTag(tags: string[] = []) {
  if (tags.length !== 1) throw new Error(`A test has exactly one type tag, found: ${tags.join(', ') || 'none'}`)
}
