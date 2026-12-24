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
