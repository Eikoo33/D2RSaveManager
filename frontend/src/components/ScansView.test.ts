import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { api, ApiError, type BackupOverview, type RunPage, type ScanRun, type Settings, type Status } from '../api'
import { store } from '../store'
import { config } from '../config'
import ScansView from './ScansView.vue'

const SCANNED = new Date(2026, 11, 7, 15, 4).getTime()
const NEXT = new Date(2026, 11, 7, 15, 14).getTime()

function run(id: number, over: Partial<ScanRun> = {}): ScanRun {
  return {
    id,
    startedAt: new Date(SCANNED).toISOString(),
    durationMs: 250,
    triggerType: 'MANUAL',
    savesDir: '/saves',
    changed: false,
    writtenFiles: 0,
    removedFiles: 0,
    characterCount: 3,
    stashCount: 1,
    itemCount: 1234,
    errorCount: 0,
    reparsedFiles: 0,
    cachedFiles: 4,
    fullRewrite: false,
    details: null,
    ...over,
  }
}
const pageOf = (items: ScanRun[], total = items.length, page = 0, size = 20): RunPage<ScanRun> => ({
  items,
  total,
  page,
  size,
})

const CHANGED = run(7, {
  startedAt: '2026-12-07T14:04:00.000Z',
  durationMs: 1530,
  triggerType: 'STARTUP',
  changed: true,
  writtenFiles: 2,
  removedFiles: 1,
  errorCount: 1,
  reparsedFiles: 3,
  cachedFiles: 5,
  fullRewrite: true,
  details: 'NEW\t/Azula\nERROR\tMules/Toto\tBad header\nREMOVED\t/Ancien\n…',
})

let scans: MockInstance<typeof api.scans>
/** configuration gardée : seuls les réglages du scan comptent ici */
const SETTINGS = { language: 'en', scanIntervalMinutes: 15, liveScanSeconds: 3, settingsVersion: 4 } as Settings

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] })
  store.status = { language: 'en', scannedAt: SCANNED, nextScanAt: NEXT, liveScan: false } as Status
  store.toasts.splice(0)
  store.revision = 0
  localStorage.clear()
  scans = vi.spyOn(api, 'scans').mockResolvedValue(pageOf([CHANGED, run(6)]))
  config.settings = SETTINGS
  config.version = 4
  vi.spyOn(api, 'settings')
  vi.spyOn(api, 'status').mockImplementation(async () => store.status!)
})

afterEach(() => {
  vi.useRealTimers()
  // le formulaire se remplit depuis la configuration gardée : l'onglet ne relit jamais les réglages
  expect(api.settings).not.toHaveBeenCalled()
})

async function view() {
  const w = mount(ScansView)
  await flushPromises()
  return w
}
type W = Awaited<ReturnType<typeof view>>

const numbers = (w: W) => w.findAll('input.num').map((i) => (i.element as HTMLInputElement).value)
const toasts = () => store.toasts.map((t) => [t.kind, t.text])
const rows = (w: W) =>
  w.findAll('li.run').map((li) => [
    li.get('.when-col').text(),
    li.get('.trig').text(),
    li.get('.target').text(),
    li.get('.result').text(),
    li.get('.dur').text(),
  ])
const buttons = (w: W) => w.findAll('.actions button')

describe('onglet Scans', () => {
  it("montre l'état du scan, les réglages et l'historique, en anglais", async () => {
    const w = await view()
    expect(scans).toHaveBeenCalledWith(0, 20)
    expect(w.get('h2').text()).toBe('Scans of the saves')
    expect(w.get('.intro').text()).toBe(
      'A scan reads the saves and keeps them in memory; its summary is recorded in the scan history. '
        + 'Only the date and size of the files are read as long as nothing changes.',
    )
    expect(w.findAll('.state-line').map((s) => s.text())).toEqual([
      'Last scan: 12/07/2026, 03:04 PM',
      'next automatic scan: 12/07/2026, 03:14 PM',
    ])
    expect(w.findAll('.line').map((l) => l.findAll('span').map((s) => s.text()))).toEqual([
      ['Automatic scan every', 'minutes'],
      ['Continuous scan while the game is running, every', 'seconds'],
    ])
    expect(w.findAll('.line small').map((s) => s.text())).toEqual([
      '0 = disabled; ⟳ reloads the saves at any time.',
      'A save written by the game is picked up immediately. 0 = disabled.',
    ])
    expect(numbers(w)).toEqual(['15', '3'])
    expect(buttons(w).map((b) => [b.text(), b.attributes('type'), b.attributes('disabled')])).toEqual([
      ['Scan now', 'button', undefined],
      ['Save', 'submit', undefined],
    ])
    expect(w.get('.list-title').text()).toBe('Scan history')
    expect(w.find('.list-empty').exists()).toBe(false)
    const started = new Date(Date.parse('2026-12-07T14:04:00Z'))
    const p = (n: number) => String(n).padStart(2, '0')
    const h12 = started.getHours() % 12 || 12
    const ampm = started.getHours() < 12 ? 'AM' : 'PM'
    expect(rows(w)).toEqual([
      [
        `12/${p(started.getDate())}/2026, ${p(h12)}:${p(started.getMinutes())} ${ampm}`,
        'Startup',
        '3 characters · 1 stash · 1,234 items',
        '2 files rewritten, 1 removed · 1 unreadable file',
        '1.5 s',
      ],
      ['12/07/2026, 03:04 PM', 'Manual', '3 characters · 1 stash · 1,234 items', 'unchanged', '250 ms'],
    ])
    expect(w.findAll('li.run').map((li) => li.classes())).toEqual([
      ['run', 'error'],
      ['run', 'idle'],
    ])
    expect(w.findAll('.trig').map((b) => b.classes())).toEqual([
      ['badge', 'trig', 'startup'],
      ['badge', 'trig', 'manual'],
    ])
    expect(w.findAll('.result .ok').length).toBe(1)
    expect(w.find('.pager').text()).toContain('1–2 of 2')
  })

  it("détaille les fichiers d'un scan : statut, personnage sans « / » de racine, erreur, détail tronqué", async () => {
    const [first, second] = (await view()).findAll('li.run')
    const title = (li: typeof first) => li.get('.files-title').text().replace(/\s+/g, ' ')
    expect(title(first)).toBe(
      '3 saves read from disk, 5 from the cache · All saves were rewritten · /saves',
    )
    expect(
      first.findAll('.files li').map((li) => [
        li.classes(),
        li.find('.status').exists() ? li.get('.status').text() : null,
        li.get('code').text(),
        li.find('.error-text').exists() ? li.get('.error-text').text() : null,
      ]),
    ).toEqual([
      [['new'], 'added', 'Azula', null],
      [['error'], 'unreadable', 'Mules/Toto', '— Bad header'],
      [['removed'], 'removed', 'Ancien', null],
      [[], null, '…', null],
    ])
    expect(title(second)).toBe('0 saves read from disk, 4 from the cache · /saves')
    expect(second.find('.files ul').exists()).toBe(false)
    expect(second.get('.files > .faint:last-child').text()).toBe('No file added, modified or removed.')
  })

  it('montre tel quel un statut ou un déclencheur inconnu, et les autres libellés connus', async () => {
    scans.mockResolvedValue(
      pageOf([
        run(1, { triggerType: 'FUTUR', details: 'BIZARRE\t/A\nMODIFIED\t/B\nREWRITTEN\t/C' }),
        run(2, { triggerType: 'SCHEDULED' }),
        run(3, { triggerType: 'CHANGE' }),
        run(4, { triggerType: 'LIVE' }),
      ]),
    )
    const w = await view()
    expect(w.findAll('.trig').map((b) => b.text())).toEqual(['FUTUR', 'Automatic', 'Change', 'Continuous'])
    expect(w.findAll('.files li .status').map((s) => s.text())).toEqual(['BIZARRE', 'modified', 'rewritten'])
  })

  it('est traduit en français', async () => {
    store.status = { language: 'fr', scannedAt: SCANNED, nextScanAt: 0, liveScan: false } as Status
    const w = await view()
    expect(w.get('h2').text()).toBe('Scans des sauvegardes')
    expect(w.get('.intro').text()).toBe(
      'Un scan lit les sauvegardes et les garde en mémoire ; son résumé est enregistré dans l\'historique des scans. '
        + 'Tant que rien ne change, seules la date et la taille des fichiers sont lues.',
    )
    expect(w.findAll('.state-line').map((s) => s.text())).toEqual([
      'Dernier scan : 07/12/2026 15:04',
      'scan automatique désactivé',
    ])
    expect(w.findAll('.line small').map((s) => s.text())[1]).toBe(
      'Une sauvegarde écrite par le jeu est prise en compte aussitôt. 0 = désactivé.',
    )
    expect(buttons(w).map((b) => b.text())).toEqual(['Scanner maintenant', 'Enregistrer'])
    expect(w.get('.list-title').text()).toBe('Historique des scans')
    expect(rows(w)[1]).toEqual([
      '07/12/2026 15:04',
      'Manuel',
      '3 personnages · 1 coffre · 1\u202f234 objets',
      'inchangé',
      '250 ms',
    ])
    expect(rows(w)[0][3]).toBe('2 fichiers réécrits, 1 retiré · 1 fichier illisible')
    expect(rows(w)[0][4]).toBe('1,5 s')
    expect(w.get('li.run .files-title').text().replace(/\s+/g, ' ')).toContain(' · Toutes les sauvegardes ont été réécrites · ')
  })

  it.each([
    [
      'en',
      [
        '0 files rewritten, 0 removed',
        '1 file rewritten, 1 removed · 1 unreadable file',
        '2 files rewritten, 2 removed · 2 unreadable files',
      ],
      [
        '0 saves read from disk, 0 from the cache · /saves',
        '1 save read from disk, 1 from the cache · /saves',
        '2 saves read from disk, 2 from the cache · /saves',
      ],
      ['0 characters · 0 stashes · 0 items', '1 character · 1 stash · 1 item', '2 characters · 2 stashes · 2 items'],
    ],
    [
      'fr',
      [
        '0 fichier réécrit, 0 retiré',
        '1 fichier réécrit, 1 retiré · 1 fichier illisible',
        '2 fichiers réécrits, 2 retirés · 2 fichiers illisibles',
      ],
      [
        '0 sauvegarde relue sur disque, 0 reprise du cache · /saves',
        '1 sauvegarde relue sur disque, 1 reprise du cache · /saves',
        '2 sauvegardes relues sur disque, 2 reprises du cache · /saves',
      ],
      [
        '0 personnage · 0 coffre · 0 objet',
        '1 personnage · 1 coffre · 1 objet',
        '2 personnages · 2 coffres · 2 objets',
      ],
    ],
  ])('accorde chaque nombre en %s : singulier ou pluriel', async (language, results, titles, contents) => {
    store.status = { language, scannedAt: SCANNED, nextScanAt: 0, liveScan: false } as Status
    const counted = (n: number) =>
      run(n + 1, {
        changed: true,
        writtenFiles: n,
        removedFiles: n,
        errorCount: n,
        reparsedFiles: n,
        cachedFiles: n,
        characterCount: n,
        stashCount: n,
        itemCount: n,
      })
    scans.mockResolvedValue(pageOf([0, 1, 2].map(counted)))
    const w = await view()
    expect(rows(w).map((r) => r[3])).toEqual(results)
    expect(w.findAll('.files-title').map((f) => f.text().replace(/\s+/g, ' '))).toEqual(titles)
    expect(rows(w).map((r) => r[2].replace(/\s+/g, ' '))).toEqual(contents)
  })

  it('signale le scan en continu quand le jeu est lancé', async () => {
    store.status = { language: 'en', scannedAt: SCANNED, nextScanAt: NEXT, liveScan: true } as Status
    expect((await view()).findAll('.state-line').map((s) => s.text())).toEqual([
      'Last scan: 12/07/2026, 03:04 PM',
      'continuous scan: the game is running, saved files are picked up immediately',
    ])
  })

  it("n'affiche aucun état tant que le statut n'est pas connu", async () => {
    store.status = null
    expect((await view()).findAll('.state-line')).toHaveLength(0)
  })

  it('annonce un historique vide, sans pagination', async () => {
    scans.mockResolvedValue(pageOf([]))
    const w = await view()
    expect(w.get('.list-empty').text()).toBe('No scan recorded.')
    expect(w.find('ol.runs').exists()).toBe(false)
    expect(w.find('.pager').exists()).toBe(false)
  })

  it("affiche l'erreur de lecture de l'historique à l'ouverture", async () => {
    scans.mockRejectedValue(new Error('Base indisponible'))
    const w = await view()
    expect(toasts()).toEqual([['error', 'Base indisponible']])
    expect(numbers(w)).toEqual(['15', '3'])
  })

  it("garde les réglages par défaut tant que la configuration n'est pas lue, puis la suit", async () => {
    config.settings = null
    const w = await view()
    expect(numbers(w)).toEqual(['10', '2'])
    expect(toasts()).toEqual([])
    config.settings = SETTINGS
    await flushPromises()
    expect(numbers(w)).toEqual(['15', '3'])
  })

  it('garde une saisie en cours si d’autres réglages sont enregistrés, pas si ceux du scan changent', async () => {
    const w = await view()
    await w.get('input.num').setValue('40')
    config.settings = { ...SETTINGS, logLevel: 'debug' }
    await flushPromises()
    expect(numbers(w)).toEqual(['40', '3'])
    config.settings = { ...SETTINGS, liveScanSeconds: 8 }
    await flushPromises()
    expect(numbers(w)).toEqual(['15', '8'])
  })
})

describe("pagination de l'historique", () => {
  it('reprend la taille de page mémorisée, ou 20 si elle est illisible', async () => {
    localStorage.setItem('d2r.scanPageSize', '50')
    await view()
    expect(scans).toHaveBeenLastCalledWith(0, 50)
    localStorage.setItem('d2r.scanPageSize', 'abc')
    await view()
    expect(scans).toHaveBeenLastCalledWith(0, 20)
  })

  it('change de page', async () => {
    scans.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    scans.mockResolvedValue(pageOf([run(2)], 45, 1))
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    expect(scans).toHaveBeenLastCalledWith(1, 20)
    expect(w.get('.pager').text()).toContain('21–40 of 45')
  })

  it('change la taille de page en gardant la première ligne affichée, et la mémorise', async () => {
    scans.mockResolvedValue(pageOf([run(1)], 245))
    const w = await view()
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(scans).toHaveBeenLastCalledWith(12, 20)
    await w.get('.pager select').setValue('50')
    await flushPromises()
    expect(scans).toHaveBeenLastCalledWith(4, 50)
    expect(localStorage.getItem('d2r.scanPageSize')).toBe('50')
  })

  it('revient à la dernière page quand la page demandée est au-delà de la fin', async () => {
    scans.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    // des scans ont été effacés entre-temps : il n'en reste que 25, la page 3 n'existe plus
    scans.mockResolvedValueOnce(pageOf([], 25, 2)).mockResolvedValueOnce(pageOf([run(9)], 25, 1))
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(scans.mock.calls.slice(1)).toEqual([
      [2, 20],
      [1, 20],
    ])
    expect(w.get('.pager').text()).toContain('21–25 of 25')
  })

  it("n'insiste pas sur la première page vide, même si le total dit le contraire", async () => {
    scans.mockResolvedValue(pageOf([], 3))
    const w = await view()
    expect(scans).toHaveBeenCalledTimes(1)
    expect(w.get('.list-empty').text()).toBe('No scan recorded.')
  })

  it("affiche l'erreur d'un changement de page ou de taille", async () => {
    scans.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    scans.mockRejectedValue(new Error('Base indisponible'))
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    await w.get('.pager select').setValue('100')
    await flushPromises()
    expect(toasts()).toEqual([
      ['error', 'Base indisponible'],
      ['error', 'Base indisponible'],
    ])
  })
})

describe('réglages et scan immédiat', () => {
  it('enregistre les réglages, reprend les valeurs du serveur et l’annonce', async () => {
    let resolve!: (s: Settings) => void
    const save = vi
      .spyOn(api, 'saveSettings')
      .mockReturnValue(new Promise<Settings>((r) => (resolve = r)))
    const w = await view()
    const [interval, live] = w.findAll('input.num')
    await interval.setValue('30')
    await live.setValue('')
    await w.get('form').trigger('submit')
    expect(save).toHaveBeenCalledWith({ scanIntervalMinutes: 30, liveScanSeconds: 0, settingsVersion: 4 })
    expect(buttons(w)[1].attributes('disabled')).toBe('')
    const saved = { ...SETTINGS, scanIntervalMinutes: 30, liveScanSeconds: 5 }
    resolve(saved)
    await flushPromises()
    expect(numbers(w)).toEqual(['30', '5'])
    // la réponse remplace la configuration gardée
    expect(config.settings).toEqual(saved)
    expect(api.status).toHaveBeenCalled()
    expect(toasts()).toEqual([['ok', 'Scan settings saved']])
    expect(buttons(w)[1].attributes('disabled')).toBeUndefined()
  })

  it("affiche l'erreur d'enregistrement et réactive le bouton", async () => {
    const save = vi.spyOn(api, 'saveSettings').mockRejectedValue(new ApiError(400, 'BAD', 'Intervalle invalide'))
    const w = await view()
    await w.get('input.num').setValue('')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save).toHaveBeenCalledWith({ scanIntervalMinutes: 0, liveScanSeconds: 3, settingsVersion: 4 })
    expect(toasts()).toEqual([['error', 'Intervalle invalide']])
    expect(numbers(w)).toEqual(['', '3'])
    expect(buttons(w)[1].attributes('disabled')).toBeUndefined()
  })

  it('réglages modifiés ailleurs : le message est affiché, le formulaire reprend les réglages relus', async () => {
    const message = 'Settings were changed elsewhere since this page read them: they were read again.'
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new ApiError(409, 'SETTINGS_CHANGED', message))
    const w = await view()
    // relus : d'autres réglages ont changé, pas ceux du scan
    vi.mocked(api.settings).mockResolvedValue({ ...SETTINGS, muleRegex: '^Mule', settingsVersion: 5 })
    vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion: 5 } as BackupOverview)
    await w.get('input.num').setValue('30')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(toasts()).toEqual([['error', message]])
    expect(numbers(w)).toEqual(['15', '3'])
    expect(config.version).toBe(5)
    // relus par la configuration gardée, à cause du refus : le seul cas où cet onglet les fait relire
    vi.mocked(api.settings).mockClear()
  })

  it("relit les sauvegardes, revient à la première page de l'historique et l'annonce", async () => {
    let resolve!: () => void
    const rescan = vi.spyOn(api, 'rescan').mockReturnValue(new Promise((r) => (resolve = () => r({} as Status))))
    scans.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    await buttons(w)[0].trigger('click')
    expect(rescan).toHaveBeenCalledTimes(1)
    expect(buttons(w)[0].attributes('disabled')).toBe('')
    resolve()
    await flushPromises()
    expect(store.revision).toBe(1)
    expect(scans).toHaveBeenLastCalledWith(0, 20)
    expect(toasts()).toEqual([['info', 'Saves reloaded']])
    expect(buttons(w)[0].attributes('disabled')).toBeUndefined()
  })

  it("affiche l'erreur du scan immédiat", async () => {
    vi.spyOn(api, 'rescan').mockRejectedValue(new Error('Jeu verrouillé'))
    const w = await view()
    await buttons(w)[0].trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Jeu verrouillé']])
    expect(store.revision).toBe(0)
    expect(buttons(w)[0].attributes('disabled')).toBeUndefined()
  })
})

describe("rafraîchissement de l'historique", () => {
  it('relit l’historique toutes les 5 s, sans erreur si le serveur est arrêté, et s’arrête au démontage', async () => {
    const w = await view()
    expect(scans).toHaveBeenCalledTimes(1)
    await w.get('input.num').setValue('40')
    scans.mockResolvedValue(pageOf([run(8)]))
    vi.advanceTimersByTime(5000)
    await flushPromises()
    expect(scans).toHaveBeenCalledTimes(2)
    expect(rows(w)).toHaveLength(1)
    scans.mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    vi.advanceTimersByTime(5000)
    await flushPromises()
    expect(scans).toHaveBeenCalledTimes(3)
    expect(toasts()).toEqual([])
    expect(rows(w)).toHaveLength(1)
    // le rafraîchissement ne touche pas au formulaire
    expect(numbers(w)).toEqual(['40', '3'])
    w.unmount()
    vi.advanceTimersByTime(20000)
    expect(scans).toHaveBeenCalledTimes(3)
  })

  it("s'arrête quand l'onglet est caché et reprend aussitôt quand il revient", async () => {
    const Host = {
      components: { ScansView },
      data: () => ({ show: true }),
      template: '<KeepAlive><ScansView v-if="show" /></KeepAlive>',
    }
    const host = mount(Host)
    await flushPromises()
    expect(scans).toHaveBeenCalledTimes(1)
    const vm = host.vm as unknown as { show: boolean }
    vm.show = false
    await flushPromises()
    vi.advanceTimersByTime(20000)
    expect(scans).toHaveBeenCalledTimes(1)
    vm.show = true
    await flushPromises()
    expect(scans).toHaveBeenCalledTimes(2)
    vi.advanceTimersByTime(5000)
    expect(scans).toHaveBeenCalledTimes(3)
    host.unmount()
    vi.advanceTimersByTime(20000)
    expect(scans).toHaveBeenCalledTimes(3)
  })
})
