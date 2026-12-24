import { expect, it, vi } from 'vitest'

// time limit of its own (90 s), like main.test.ts: it imports the whole page dynamically, item images included, which is
// slow on /mnt/c and under the load of the other suites
it('mounts the overlay in the #app element of its page', async () => {
  // no backend: the call to the API stays pending
  vi.stubGlobal('fetch', vi.fn(() => new Promise(() => {})))
  document.body.innerHTML = '<div id="app"></div>'
  await import('./overlay')
  expect(document.querySelector('#app .overlay-band')).not.toBeNull()
  vi.unstubAllGlobals()
}, 90_000)
