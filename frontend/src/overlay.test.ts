import { expect, it, vi } from 'vitest'

it('mounts the overlay in the #app element of its page', async () => {
  // no backend: the call to the API stays pending
  vi.stubGlobal('fetch', vi.fn(() => new Promise(() => {})))
  document.body.innerHTML = '<div id="app"></div>'
  await import('./overlay')
  expect(document.querySelector('#app .overlay-band')).not.toBeNull()
  vi.unstubAllGlobals()
})
