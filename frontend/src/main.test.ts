import { expect, it, vi } from 'vitest'

// délai propre à ce test (90 s) : il importe dynamiquement toute l'application, ce qui est lent sur /mnt/c (près de
// 30 s seul), et la limite doit tenir sous la charge des autres suites lancées en parallèle
it("monte l'application dans l'élément #app de la page", async () => {
  // aucun backend : les appels à l'API restent en attente, la page affiche son état initial (en anglais par défaut)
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
  vi.unstubAllGlobals()
}, 90_000)
