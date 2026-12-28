/** @module-tag integration */
import { expect, it, vi } from 'vitest'

// time limit of its own for this test (90 s), as in main.test.ts: it imports the whole overlay page dynamically, which
// is slow on /mnt/c under the load of the other suites run in parallel
it('mounts the overlay in the #app element of its page', async () => {
  // no backend: the call to the API stays pending
  vi.stubGlobal('fetch', vi.fn(() => new Promise(() => {})))
  document.body.innerHTML = '<div id="app"></div>'
  await import('./overlay')
  expect(document.querySelector('#app .overlay-band')).not.toBeNull()
  vi.unstubAllGlobals()
}, 90_000)

/** sources of the front end, by path */
const sources = import.meta.glob<string>(['./**/*.{ts,vue}', '!./**/*.test.ts'], {
  eager: true,
  query: '?raw',
  import: 'default',
})

/** the source `path` and every source that it imports, near or far */
function importedBy(path: string, seen = new Set<string>()): Set<string> {
  if (!(path in sources) || seen.has(path)) return seen
  seen.add(path)
  for (const [, target] of sources[path].matchAll(/from '(\.[^']+)'/g)) {
    const file = new URL(target, `file:///${path}`).pathname.replace('/', './')
    importedBy(/\.(ts|vue)$/.test(file) ? file : `${file}.ts`, seen)
  }
  return seen
}

/** calls of the API that move an item, or archive a character */
const MOVES = /api\s*\.\s*(move|moveItem|previewMove\w*|previewItemMove\w*)\b/

// the overlay runs above the game: it never moves an item, it only marks it in the buffer
it('has no source that calls a route of the move', () => {
  const page = [...importedBy('./overlay.ts')]
  expect(page).toContain('./components/overlay/OverlayCardActions.vue')
  expect(page.filter((path) => MOVES.test(sources[path]))).toEqual([])
  // the pattern finds these calls in the application
  expect(MOVES.test(sources['./components/transfer/move/MoveView.vue'])).toBe(true)
})
