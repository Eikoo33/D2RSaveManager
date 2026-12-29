/** @module-tag integration */
import { expect, it, vi } from 'vitest'

// time limit of its own for this test (90 s): it imports the whole application dynamically, which is slow on /mnt/c
// (nearly 30 s alone), and the limit must hold under the load of the other suites run in parallel
it('mounts the application in the #app element of the page', async () => {
  // no backend: the calls to the API stay pending, the page shows its initial state (in English by default)
  vi.stubGlobal('fetch', vi.fn(() => new Promise(() => {})))
  document.body.innerHTML = '<div id="app"></div>'
  await import('./main')
  const root = document.getElementById('app')!
  expect(root.querySelector('header h1')?.textContent).toBe('D2R Save Manager')
  expect([...root.querySelectorAll('[role="tab"]')].map((b) => b.textContent)).toEqual([
    'Characters',
    'Items',
    'Collection',
    'Transfer',
    'Backups',
    'Scans',
  ])
  // the page follows what moves the focus, for the checkboxes shown on hover
  root.dispatchEvent(new Event('pointerdown', { bubbles: true }))
  expect(document.documentElement.hasAttribute('data-pointer-focus')).toBe(true)
  vi.unstubAllGlobals()
}, 90_000)
