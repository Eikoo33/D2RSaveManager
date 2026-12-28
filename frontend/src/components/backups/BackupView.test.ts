/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { defineComponent, h, KeepAlive, ref } from 'vue'
import { api, ApiError, type BackupOverview, type CharacterInfo, type GameMode, type Status } from '../../api'
import { backups, newBackups } from '../../backups'
import { backupOverview, backupRun, runPage } from '../../backups.fixture'
import { config } from '../../config'
import { store } from '../../store'
import BackupView from './BackupView.vue'

enableAutoUnmount(afterEach)

const AZULA = {
  id: '/Azula',
  name: 'Azula',
  folder: '',
  className: 'Amazon',
  gold: 0,
  stashGold: 0,
  files: [] as string[],
  homonymFolders: [] as string[],
} as CharacterInfo
const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

let runs: MockInstance<typeof api.backupRuns>
let copies: MockInstance<typeof api.backupCopies>

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] })
  localStorage.clear()
  Object.assign(backups, newBackups())
  config.backup = null
  config.version = undefined
  // the game mode shown has saves
  store.status = { language: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  store.toasts.splice(0)
  runs = vi.spyOn(api, 'backupRuns').mockResolvedValue(runPage([]))
  copies = vi.spyOn(api, 'backupCopies').mockResolvedValue([])
})

afterEach(() => {
  vi.useRealTimers()
})

/** the tab mounted: kept settings and state served by the API, both taken from `over` */
async function view(over: Partial<BackupOverview> = {}) {
  config.backup = backupOverview(over)
  config.version = 1
  vi.spyOn(api, 'backup').mockResolvedValue(backupOverview(over))
  const w = mount(BackupView)
  await flushPromises()
  return w
}
type W = Awaited<ReturnType<typeof view>>

const toasts = () => store.toasts.map((t) => [t.kind, t.text])
const titles = (w: W) => w.findAll('h2.window-title').map((title) => title.text())
const folder = (w: Pick<VueWrapper, 'get'>) => w.get<HTMLInputElement>('.settings input[type="text"]')
const runReason = (w: W) => w.get('.state .run-reason').text()

/** one period of the periodic reading */
async function fiveSeconds() {
  vi.advanceTimersByTime(5000)
  await flushPromises()
}

describe('page of the Backups tab', () => {
  it('shows the state, the backups to restore, the history and the settings together, without sub-tabs', async () => {
    const w = await view()
    expect(titles(w)).toEqual(['Backup of the saves', 'Restore', 'History', 'Settings'])
    expect(w.find('[role="tablist"]').exists()).toBe(false)
    expect(w.find('[role="tab"]').exists()).toBe(false)
  })

  it('is translated into French', async () => {
    store.status = { ...store.status!, language: 'fr' }
    expect(titles(await view())).toEqual(['Backup des sauvegardes', 'Restauration', 'Historique', 'Paramétrage'])
  })

  it('keeps the settings on the right, next to the three windows of the daily use', async () => {
    const w = await view()
    const [work, settings] = w.get('.settings-page > .settings-grid').element.children
    expect([...work.querySelectorAll('.window')].map((e) => e.classList[0])).toEqual(['state', 'restore', 'history'])
    expect(settings.classList).toContain('settings')
  })
})

describe('reading of the backups', () => {
  it('reads the state and the history once for the four windows, then every 5 seconds', async () => {
    const w = await view()
    expect(api.backup).toHaveBeenCalledTimes(1)
    expect(runs).toHaveBeenCalledTimes(1)
    vi.mocked(api.backup).mockResolvedValue(backupOverview({ running: true }))
    runs.mockResolvedValue(runPage([backupRun(8)]))
    await fiveSeconds()
    expect(api.backup).toHaveBeenCalledTimes(2)
    expect(runs).toHaveBeenCalledTimes(2)
    expect(runReason(w)).toBe('Backup in progress…')
    expect(w.findAll('.history-row')).toHaveLength(1)
  })

  it('never touches what is being typed in the settings', async () => {
    const w = await view({ git: true, gitMessage: 'old one' })
    await folder(w).setValue('/being/typed')
    vi.mocked(api.backup).mockResolvedValue(backupOverview({ dir: '/other', git: true, gitMessage: 'read again' }))
    await fiveSeconds()
    expect(folder(w).element.value).toBe('/being/typed')
    expect(w.get<HTMLInputElement>('.msg-line input').element.value).toBe('old one')
  })

  it('shows the error of the first reading', async () => {
    vi.spyOn(api, 'backup').mockRejectedValue(new ApiError(500, 'IO', 'Server unavailable'))
    mount(BackupView)
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Server unavailable']])
  })

  it('stays silent when a later reading fails, the last known state kept', async () => {
    const w = await view({ running: true })
    vi.mocked(api.backup).mockRejectedValue(new ApiError(0, 'OFFLINE', 'offline'))
    await fiveSeconds()
    expect(api.backup).toHaveBeenCalledTimes(2)
    expect(toasts()).toEqual([])
    expect(runReason(w)).toBe('Backup in progress…')
  })

  it('stops while the tab is hidden, reads at once when it comes back, what was typed kept', async () => {
    config.backup = backupOverview()
    vi.spyOn(api, 'backup').mockResolvedValue(backupOverview())
    const shown = ref(true)
    const w = mount(defineComponent(() => () => h(KeepAlive, null, [shown.value ? h(BackupView) : h('p')])))
    await flushPromises()
    await folder(w).setValue('/being/typed')
    shown.value = false
    await flushPromises()
    vi.advanceTimersByTime(20000)
    expect(api.backup).toHaveBeenCalledTimes(1)
    shown.value = true
    await flushPromises()
    expect(api.backup).toHaveBeenCalledTimes(2)
    expect(folder(w).element.value).toBe('/being/typed')
    await fiveSeconds()
    expect(api.backup).toHaveBeenCalledTimes(3)
    w.unmount()
    vi.advanceTimersByTime(20000)
    expect(api.backup).toHaveBeenCalledTimes(3)
  })
})

describe('windows that follow each other', () => {
  it('lists the dated backups again when an automatic run ends, seen within 5 seconds, and only then', async () => {
    const w = await view({ lastRun: backupRun(1) })
    await fiveSeconds()
    expect(copies).toHaveBeenCalledTimes(1)
    vi.mocked(api.backup).mockResolvedValue(backupOverview({ lastRun: backupRun(2) }))
    copies.mockResolvedValue([{ day: '20261217-ROTW', date: '2026-12-17', characterCount: 3 }])
    await fiveSeconds()
    expect(copies).toHaveBeenCalledTimes(2)
    expect(w.findAll('.restore .date').map((d) => d.text())).toEqual(['Thursday, December 17, 2026'])
  })

  it('lists the backups of the folder that has just been saved, and shows it in the state', async () => {
    copies.mockRejectedValueOnce(new ApiError(400, 'BAD_REQUEST', 'No backup folder is set.'))
    const w = await view({ dir: '', dirExists: false })
    expect(w.get('.restore .error-text').text()).toBe('No backup folder is set.')
    vi.spyOn(api, 'saveBackup').mockResolvedValue(backupOverview({ dir: '/new' }))
    copies.mockResolvedValue([{ day: '20261217-ROTW', date: '2026-12-17', characterCount: 3 }])
    await folder(w).setValue('/new')
    await w.get('.settings form').trigger('submit')
    await flushPromises()
    expect(copies).toHaveBeenCalledTimes(2)
    expect(w.findAll('.restore .copy')).toHaveLength(1)
    expect(w.find('.restore .error-text').exists()).toBe(false)
    expect(w.find('.state .run-reason').exists()).toBe(false)
  })

  it('goes back to the first page of the history after “Back up now”', async () => {
    runs.mockResolvedValue(runPage([backupRun(1)], 45))
    const w = await view()
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    const last = backupRun(2, { copiedFiles: 3 })
    vi.spyOn(api, 'runBackup').mockResolvedValue(backupOverview({ lastRun: last }))
    runs.mockResolvedValue(runPage([last, backupRun(1)], 46))
    await w.get('.state button.run').trigger('click')
    await flushPromises()
    expect(runs).toHaveBeenLastCalledWith(0, 20)
    expect(w.findAll('.history-row')).toHaveLength(2)
  })
})

describe('height of the Restore window', () => {
  it('follows .copy-head, which the window shows only while a backup is open', async () => {
    copies.mockResolvedValue([{ day: '20261217-ROTW', date: '2026-12-17', characterCount: 1 }])
    vi.spyOn(api, 'backupCharacters').mockResolvedValue([AZULA])
    const w = await view()
    expect(w.find('.work .copy-head').exists()).toBe(false)
    await w.get('.restore .copy').trigger('click')
    await flushPromises()
    expect(w.find('.work .copy-head').exists()).toBe(true)
    await w.get('.copy-head button.back').trigger('click')
    expect(w.find('.work .copy-head').exists()).toBe(false)
  })
})

describe('sheet of a character of a backup', () => {
  /** the tab with the sheet of Azula opened from its row, which has the focus */
  async function sheetOpen() {
    copies.mockResolvedValue([{ day: '20261217-ROTW', date: '2026-12-17', characterCount: 1 }])
    vi.spyOn(api, 'backupCharacters').mockResolvedValue([AZULA])
    vi.spyOn(api, 'backupCharacter').mockReturnValue(new Promise(() => {}))
    config.backup = backupOverview()
    vi.spyOn(api, 'backup').mockResolvedValue(backupOverview())
    const w = mount(BackupView, { attachTo: document.body })
    await flushPromises()
    await w.get('.restore .copy').trigger('click')
    await flushPromises()
    const row = w.get<HTMLElement>('.restore .character')
    row.element.focus()
    await row.trigger('click')
    return { w, row: row.element }
  }

  it('opens in a window over the four windows of the tab, outside the page they share', async () => {
    const { w } = await sheetOpen()
    expect(api.backupCharacter).toHaveBeenCalledWith('20261217-ROTW', '', 'Azula', undefined)
    const sheet = w.get('[role="dialog"]')
    expect(sheet.get('.sheet-name').text()).toBe('Azula')
    expect(sheet.element.contains(document.activeElement)).toBe(true)
    // a fixed element inside the page would be placed in it by some browsers: it is a query container
    expect(w.find('.settings-page [role="dialog"]').exists()).toBe(false)
    expect(titles(w)).toEqual(['Backup of the saves', 'Restore', 'History', 'Settings'])
  })

  it.each([
    ['Escape', (w: W) => w.get('[role="dialog"]').trigger('keydown', { key: 'Escape' })],
    ['the cross', (w: W) => w.get('[role="dialog"] button.close').trigger('click')],
  ])('closes with %s: the focus goes back to its row, in the characters left as they were', async (_by, close) => {
    const { w, row } = await sheetOpen()
    await close(w)
    expect(w.find('[role="dialog"]').exists()).toBe(false)
    expect(w.get('.restore .character').element).toBe(row)
    expect(document.activeElement).toBe(row)
    expect(api.backupCharacters).toHaveBeenCalledTimes(1)
  })
})
