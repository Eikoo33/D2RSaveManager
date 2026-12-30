/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type LogEntry, type LogLevel, type LogView, type Settings, type Status } from '../../api'
import { store } from '../../store'
import { config } from '../../config'
import ButtonIcon from '../common/ButtonIcon.vue'
import LogPanel from './LogPanel.vue'

/** log of the backend, from the oldest event to the most recent */
const VIEW: LogView = {
  entries: [
    { time: '2026-12-17 23:59:56.508', level: 'INFO', category: 'scan', message: 'Scan done', details: [] },
    {
      time: '2026-12-18 13:21:02.114',
      level: 'ERROR',
      category: 'git',
      message: 'git push failed',
      details: ['fatal: unable to access', 'remote: denied'],
    },
    { time: '2026-12-18 13:21:05.000', level: 'WARN', category: 'move', message: 'Item skipped', details: [] },
  ],
  categories: ['git', 'move', 'scan'],
}

/** answer of `n` events of information */
const many = (n: number): LogView => ({
  entries: Array.from({ length: n }, (): LogEntry => ({ ...VIEW.entries[0] })),
  categories: [],
})

async function open() {
  const w = mount(LogPanel, { attachTo: document.body })
  await flushPromises()
  return w
}

type Wrapper = Awaited<ReturnType<typeof open>>
const rows = (w: Wrapper) =>
  w.findAll('tbody tr.entry').map((r) => r.findAll('td').map((c) => c.text().replace(/\s+/g, ' ')))
const selects = (w: Wrapper) => w.findAll('select')
const buttonNamed = (w: Wrapper, name: string) => w.findAll('button').find((b) => b.text() === name)!
const summary = (w: Wrapper) => w.get('.summary').findAll(':scope > span').map((s) => s.text().replace(/\s+/g, ' '))

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  vi.spyOn(api, 'logs').mockResolvedValue(VIEW)
  config.settings = written('debug')
  vi.spyOn(api, 'settings')
})
afterEach(() => {
  // the level written is read in the kept configuration, never asked to the backend
  expect(api.settings).not.toHaveBeenCalled()
})

/** settings of which only the level written matters here */
const written = (logLevel: LogLevel) => ({ logLevel }) as Settings
const levelOptions = (w: Wrapper) => selects(w)[0].findAll('option')

describe('log', () => {
  it('reads the last events when it opens and shows them in four columns, the most recent on top', async () => {
    const w = await open()
    expect(api.logs).toHaveBeenCalledWith({ level: 'debug', category: '', lines: 200 })
    expect(w.findAll('thead th').map((c) => c.text())).toEqual(['Time', 'Level', 'Category', 'Message'])
    expect(rows(w)).toEqual([
      ['13:21:05.000', 'Warning', 'move', 'Item skipped'],
      ['13:21:02.114', 'Error', 'git', 'git push failed Details (2)'],
      ['23:59:56.508', 'Information', 'scan', 'Scan done'],
    ])
  })

  it('writes each day once, on a row above its events', async () => {
    const w = await open()
    expect(w.findAll('tbody tr').map((r) => [r.classes()[0], r.get('td').text()])).toEqual([
      ['day', '2026-12-18'],
      ['entry', '13:21:05.000'],
      ['entry', '13:21:02.114'],
      ['day', '2026-12-17'],
      ['entry', '23:59:56.508'],
    ])
    expect(w.get('tr.day td').attributes('colspan')).toBe('4')
  })

  it('gives the row of an error and of a warning its own look, not the one of an information', async () => {
    const w = await open()
    const [warning, error, information] = w.findAll('tbody tr.entry')
    expect(warning.classes()).toContain('warn')
    expect(warning.find('.error-text').exists()).toBe(false)
    expect(error.classes()).toContain('error')
    expect(error.findAll('td.error-text').map((c) => c.classes()[0])).toEqual(['level', 'message'])
    expect(information.classes()).toEqual(['entry'])
    expect(information.find('.error-text').exists()).toBe(false)
  })

  it('folds the further lines under their event, and unfolds them with a framed button', async () => {
    const w = await open()
    const button = w.get('tbody tr.entry button')
    expect(button.classes()).not.toContain('ghost')
    expect(button.classes()).toContain('small')
    expect(button.attributes('aria-expanded')).toBe('false')
    expect(w.find('tbody tr.details').exists()).toBe(false)
    await button.trigger('click')
    expect(button.attributes('aria-expanded')).toBe('true')
    const details = w.get('tbody tr.entry.error + tr.details')
    expect(details.text()).toBe('fatal: unable to access\nremote: denied')
    await button.trigger('click')
    expect(w.find('tbody tr.details').exists()).toBe(false)
  })

  it('filters by minimum level, named as such, and by category, both offered by the backend', async () => {
    const w = await open()
    const [level, category] = selects(w)
    expect(level.findAll('option').map((o) => [o.attributes('value'), o.text()])).toEqual([
      ['error', 'Error only'],
      ['warn', 'Warning and more serious'],
      ['info', 'Information and more serious'],
      ['debug', 'Debug and more serious'],
    ])
    expect(category.findAll('option').map((o) => [o.attributes('value'), o.text()])).toEqual([
      ['', 'All categories'],
      ['git', 'git'],
      ['move', 'move'],
      ['scan', 'scan'],
    ])
    await level.setValue('warn')
    await flushPromises()
    expect(api.logs).toHaveBeenLastCalledWith({ level: 'warn', category: '', lines: 200 })
    await category.setValue('git')
    await flushPromises()
    expect(api.logs).toHaveBeenLastCalledWith({ level: 'warn', category: 'git', lines: 200 })
    expect(w.findAll('.field-label').map((s) => s.text())).toEqual(['Minimum level', 'Category'])
  })

  it('reads the log again with Refresh, and folds the further lines', async () => {
    const w = await open()
    await w.get('tbody tr.entry button').trigger('click')
    const refresh = buttonNamed(w, 'Refresh')
    expect(refresh.getComponent(ButtonIcon).props('name')).toBe('refresh')
    // normal size, as high as the lists of the filters
    expect(refresh.classes()).not.toContain('ghost')
    expect(refresh.classes()).not.toContain('small')
    await refresh.trigger('click')
    await flushPromises()
    expect(api.logs).toHaveBeenCalledTimes(2)
    expect(w.find('tbody tr.details').exists()).toBe(false)
  })

  it('opens the folder of the logs with a framed text button', async () => {
    const openFolder = vi.spyOn(api, 'openLogFolder').mockResolvedValue(undefined)
    const w = await open()
    const button = buttonNamed(w, 'Open the logs folder')
    expect(button.classes()).not.toContain('ghost')
    expect(button.classes()).not.toContain('small')
    const icon = button.getComponent(ButtonIcon)
    expect(icon.props('name')).toBe('openFolder')
    expect(icon.element.parentElement).toBe(button.element)
    await button.trigger('click')
    await flushPromises()
    expect(openFolder).toHaveBeenCalledOnce()
    expect(store.toasts).toEqual([])
  })

  it('tells that the folder could not be opened', async () => {
    vi.spyOn(api, 'openLogFolder').mockRejectedValue(new ApiError(500, 'ERROR', 'Explorer failed'))
    const w = await open()
    await buttonNamed(w, 'Open the logs folder').trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Explorer failed']])
  })

  it('says when there is no event, without a count', async () => {
    vi.spyOn(api, 'logs').mockResolvedValue({ entries: [], categories: [] })
    const w = await open()
    expect(w.find('table').exists()).toBe(false)
    expect(w.get('.empty').text()).toBe('No lines')
    expect(summary(w)).toEqual(['Level written at present: Debug (General tab)'])
  })

  it('says that it loads', () => {
    vi.spyOn(api, 'logs').mockReturnValue(new Promise(() => {}))
    const w = mount(LogPanel)
    expect(w.get('.empty').text()).toBe('Loading…')
  })

  it('shows a failed reading as an error, cleared by the next reading', async () => {
    vi.spyOn(api, 'logs').mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await open()
    expect(w.get('p.error-text').text()).toBe('Could not read the log: Backend unreachable')
    expect(w.find('table').exists()).toBe(false)
    await buttonNamed(w, 'Refresh').trigger('click')
    await flushPromises()
    expect(w.find('p.error-text').exists()).toBe(false)
    expect(rows(w)).toHaveLength(3)
  })

  it('shows its texts in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(w.findAll('thead th').map((c) => c.text())).toEqual(['Heure', 'Niveau', 'Catégorie', 'Message'])
    expect(w.findAll('.filters button').map((b) => b.text())).toEqual([
      'Actualiser',
      'Ouvrir le dossier des journaux',
    ])
    expect(w.findAll('.field-label').map((s) => s.text())).toEqual(['Niveau minimal', 'Catégorie'])
    expect(selects(w)[0].findAll('option').map((o) => o.text())).toEqual([
      'Erreur seulement',
      'Avertissement et plus graves',
      'Information et plus graves',
      'Débogage et plus graves',
    ])
    expect(selects(w)[1].findAll('option')[0].text()).toBe('Toutes les catégories')
    expect(w.get('tbody tr.entry button').text()).toBe('Détails (2)')
  })

  it('shows them in French, empty or failed', async () => {
    store.status = { language: 'fr' } as Status
    const logs = vi.spyOn(api, 'logs').mockResolvedValueOnce({ entries: [], categories: [] })
    const w = await open()
    expect(w.get('.empty').text()).toBe('Aucune ligne')
    logs.mockRejectedValueOnce(new Error('Panne'))
    await buttonNamed(w, 'Actualiser').trigger('click')
    await flushPromises()
    expect(w.get('p.error-text').text()).toBe('Impossible de lire le journal : Panne')
  })
})

describe('number of events', () => {
  it('says how many events are shown, and how many errors and warnings they hold', async () => {
    const w = await open()
    expect(summary(w).slice(0, 2)).toEqual(['The last 3 events, the most recent on top.', '1 error 1 warning'])
    vi.mocked(api.logs).mockResolvedValue(many(1))
    await buttonNamed(w, 'Refresh').trigger('click')
    await flushPromises()
    expect(summary(w).slice(0, 2)).toEqual(['1 event.', '0 errors 0 warnings'])
  })

  it('says it in French, where 0 is singular', async () => {
    store.status = { language: 'fr' } as Status
    vi.mocked(api.logs).mockResolvedValue(many(2))
    const w = await open()
    expect(summary(w).slice(0, 2)).toEqual([
      'Les 2 derniers événements, le plus récent en haut.',
      '0 erreur 0 avertissement',
    ])
  })

  it('shows 200 more events at each request, up to the 1000 that the route gives', async () => {
    const logs = vi.mocked(api.logs).mockImplementation(async ({ lines } = {}) => many(lines!))
    const w = await open()
    for (const lines of [400, 600, 800, 1000]) {
      const more = w.get('.table-wrap button.more')
      expect(more.text()).toBe('Show more events')
      await more.trigger('click')
      await flushPromises()
      expect(logs).toHaveBeenLastCalledWith({ level: 'debug', category: '', lines })
    }
    expect(rows(w)).toHaveLength(1000)
    expect(summary(w)[0]).toBe('The last 1,000 events, the most recent on top.')
    expect(w.find('button.more').exists()).toBe(false)
  })

  it('keeps the button, and its focus, while more events are read', async () => {
    const logs = vi.mocked(api.logs).mockResolvedValue(many(200))
    const w = await open()
    const more = w.get<HTMLButtonElement>('button.more')
    more.element.focus()
    logs.mockReturnValue(new Promise(() => {}))
    await more.trigger('click')
    await more.trigger('click')
    // a second click while they are read asks for nothing more
    expect(logs.mock.calls.map(([filter]) => filter!.lines)).toEqual([200, 400])
    expect(document.activeElement).toBe(w.get('button.more').element)
  })

  it('offers no more events when the log holds no other', async () => {
    const w = await open()
    expect(w.find('button.more').exists()).toBe(false)
  })
})

describe('level written at present', () => {
  it('opens the filter on it, and marks the entries of the filter below it, still selectable', async () => {
    config.settings = written('info')
    const w = await open()
    expect((selects(w)[0].element as HTMLSelectElement).value).toBe('info')
    expect(api.logs).toHaveBeenLastCalledWith({ level: 'info', category: '', lines: 200 })
    expect(summary(w)[2]).toBe('Level written at present: Information (General tab)')
    expect(levelOptions(w).map((o) => [o.attributes('value'), o.text(), o.attributes('disabled')])).toEqual([
      ['error', 'Error only', undefined],
      ['warn', 'Warning and more serious', undefined],
      ['info', 'Information and more serious', undefined],
      ['debug', 'Debug and more serious (not written at present)', undefined],
    ])
  })

  it('has a link to the tab that sets it', async () => {
    const w = await open()
    const link = w.get('.summary button.link')
    expect(link.text()).toBe('General')
    await link.trigger('click')
    expect(w.emitted('openGeneral')).toHaveLength(1)
  })

  it('marks every level less serious than the setting', async () => {
    config.settings = written('warn')
    const w = await open()
    expect(levelOptions(w).map((o) => o.text())).toEqual([
      'Error only',
      'Warning and more serious',
      'Information and more serious (not written at present)',
      'Debug and more serious (not written at present)',
    ])
  })

  it('follows the level of the kept configuration, without moving the filter', async () => {
    config.settings = written('info')
    const w = await open()
    config.settings = written('error')
    await flushPromises()
    expect(summary(w)[2]).toBe('Level written at present: Error (General tab)')
    expect(levelOptions(w).map((o) => o.text())[1]).toBe('Warning and more serious (not written at present)')
    expect((selects(w)[0].element as HTMLSelectElement).value).toBe('info')
  })

  it('shows every event, without a level nor a mark, while the configuration is not read', async () => {
    config.settings = null
    const w = await open()
    expect(api.logs).toHaveBeenLastCalledWith({ level: 'debug', category: '', lines: 200 })
    expect(rows(w)).toHaveLength(3)
    expect(summary(w)).toHaveLength(2)
    expect(levelOptions(w).map((o) => o.text())[3]).toBe('Debug and more serious')
    expect(w.find('p.error-text').exists()).toBe(false)
  })

  it('says it in French', async () => {
    store.status = { language: 'fr' } as Status
    config.settings = written('info')
    const w = await open()
    expect(summary(w)[2]).toBe('Niveau écrit actuellement : Information (onglet Général)')
    expect(levelOptions(w).map((o) => o.text())[3]).toBe('Débogage et plus graves (non écrit actuellement)')
  })
})

describe('sub-tabs, one per log', () => {
  /** log of the overlay: the categories are those of every log, whatever the source */
  const OVERLAY: LogView = {
    entries: [
      { time: '2026-12-26 20:15:00.000', level: 'WARN', category: 'overlay', message: 'Page refused', details: [] },
    ],
    categories: VIEW.categories,
  }
  const tabs = (w: Wrapper) => w.findAll('.subtabs [role="tab"]')
  const show = async (w: Wrapper, name: string) => {
    await tabs(w).find((b) => b.text() === name)!.trigger('click')
    await flushPromises()
  }
  /** opens the panel, then the sub-tab of the overlay */
  const openOverlay = async () => {
    vi.mocked(api.logs).mockImplementation(async ({ source } = {}) => (source === 'overlay' ? OVERLAY : VIEW))
    const w = await open()
    await show(w, 'Overlay')
    return w
  }

  it('opens on the log of the application, beside the one of the overlay', async () => {
    const w = await open()
    expect(tabs(w).map((b) => [b.text(), b.attributes('aria-selected')])).toEqual([
      ['Application', 'true'],
      ['Overlay', 'false'],
    ])
    expect(w.get('.subtabs').attributes('role')).toBe('tablist')
    expect(w.get('[role="tabpanel"]').find('table').exists()).toBe(true)
  })

  it('reads the log of the overlay on its sub-tab, from the level it always writes, without a category', async () => {
    const w = await openOverlay()
    expect(tabs(w).map((b) => b.attributes('aria-selected'))).toEqual(['false', 'true'])
    expect(api.logs).toHaveBeenCalledTimes(2)
    expect(api.logs).toHaveBeenLastCalledWith({ source: 'overlay', level: 'info', lines: 200 })
    expect(rows(w).map((r) => r.at(-1))).toEqual(['Page refused'])
  })

  it('offers on the overlay the same filter by level, without a category, a level written nor a mark', async () => {
    config.settings = written('error')
    const w = await openOverlay()
    expect(w.findAll('.field-label').map((s) => s.text())).toEqual(['Minimum level'])
    expect((selects(w)[0].element as HTMLSelectElement).value).toBe('info')
    expect(levelOptions(w).map((o) => o.text())).toEqual([
      'Error only',
      'Warning and more serious',
      'Information and more serious',
      'Debug and more serious',
    ])
    expect(summary(w)).toEqual(['1 event.', '0 errors 1 warning'])
    await selects(w)[0].setValue('error')
    await flushPromises()
    expect(api.logs).toHaveBeenLastCalledWith({ source: 'overlay', level: 'error', lines: 200 })
  })

  it('has no column of the category on the overlay, the message staying above its further lines', async () => {
    const [entry] = OVERLAY.entries
    const w = await openOverlay()
    vi.mocked(api.logs).mockResolvedValue({ ...OVERLAY, entries: [{ ...entry, details: ['taken'] }] })
    await buttonNamed(w, 'Refresh').trigger('click')
    await flushPromises()
    expect(w.findAll('thead th').map((c) => c.text())).toEqual(['Time', 'Level', 'Message'])
    expect(rows(w)).toEqual([['20:15:00.000', 'Warning', 'Page refused Details (1)']])
    expect(w.get('tr.day td').attributes('colspan')).toBe('3')
    await w.get('tr.entry button').trigger('click')
    expect(w.findAll('tr.details td').map((c) => [c.attributes('colspan'), c.text()])).toEqual([
      ['2', ''],
      [undefined, 'taken'],
    ])
  })

  it('says that the overlay has written nothing yet, not when the filter may hide what it wrote', async () => {
    vi.mocked(api.logs).mockResolvedValue({ entries: [], categories: VIEW.categories })
    const w = await open()
    expect(w.get('.empty').text()).toBe('No lines')
    await show(w, 'Overlay')
    const empty = 'The overlay has not written any event yet.'
    expect(w.get('.empty').text()).toBe(empty)
    expect(summary(w)).toEqual([])
    for (const [level, text] of [['warn', 'No lines'], ['error', 'No lines'], ['debug', empty]]) {
      await selects(w)[0].setValue(level)
      await flushPromises()
      expect(w.get('.empty').text()).toBe(text)
    }
  })

  it('keeps the filters of each sub-tab while the tab stays open, and reads its log each time it opens', async () => {
    const w = await openOverlay()
    await selects(w)[0].setValue('error')
    await show(w, 'Application')
    expect(api.logs).toHaveBeenLastCalledWith({ level: 'debug', category: '', lines: 200 })
    await selects(w)[0].setValue('warn')
    await selects(w)[1].setValue('git')
    vi.mocked(api.logs).mockClear()
    await show(w, 'Overlay')
    await show(w, 'Application')
    expect(vi.mocked(api.logs).mock.calls).toEqual([
      [{ source: 'overlay', level: 'error', lines: 200 }],
      [{ level: 'warn', category: 'git', lines: 200 }],
    ])
    expect(selects(w).map((s) => (s.element as HTMLSelectElement).value)).toEqual(['warn', 'git'])
  })

  it('never shows under one sub-tab the answer of the other one, even late', async () => {
    let answer = (_: LogView) => {}
    vi.mocked(api.logs).mockImplementation(({ source } = {}) =>
      source === 'overlay' ? Promise.resolve(OVERLAY) : new Promise((resolve) => (answer = resolve)),
    )
    const w = await open()
    await show(w, 'Overlay')
    answer(VIEW)
    await flushPromises()
    expect(rows(w).map((r) => r.at(-1))).toEqual(['Page refused'])
  })

  it('reads the log of the overlay again with Refresh, and 200 more events at a request', async () => {
    const w = await openOverlay()
    await buttonNamed(w, 'Refresh').trigger('click')
    await flushPromises()
    expect(api.logs).toHaveBeenCalledTimes(3)
    expect(api.logs).toHaveBeenLastCalledWith({ source: 'overlay', level: 'info', lines: 200 })
    vi.mocked(api.logs).mockImplementation(async ({ lines } = {}) => many(lines!))
    await buttonNamed(w, 'Refresh').trigger('click')
    await flushPromises()
    await w.get('button.more').trigger('click')
    await flushPromises()
    expect(api.logs).toHaveBeenLastCalledWith({ source: 'overlay', level: 'info', lines: 400 })
  })

  it('shows its texts in French', async () => {
    store.status = { language: 'fr' } as Status
    vi.mocked(api.logs).mockResolvedValue({ entries: [], categories: [] })
    const w = await open()
    expect(tabs(w).map((b) => b.text())).toEqual(['Application', 'Overlay'])
    await show(w, 'Overlay')
    expect(w.get('.empty').text()).toBe("L'overlay n'a encore écrit aucun événement.")
  })
})
