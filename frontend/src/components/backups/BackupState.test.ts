/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type Status } from '../../api'
import { backups, keepOverview, newBackups } from '../../backups'
import { backupOverview, backupRun, runPage } from '../../backups.fixture'
import { store } from '../../store'
import ButtonIcon from '../common/ButtonIcon.vue'
import source from './BackupState.vue?raw'
import BackupState from './BackupState.vue'

const NEXT_GAME = new Date(2026, 11, 8, 9, 35).getTime()
const NEXT_DAILY = new Date(2026, 11, 8, 22, 0).getTime()

enableAutoUnmount(afterEach)

beforeEach(() => {
  Object.assign(backups, newBackups())
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  vi.spyOn(api, 'backupRuns').mockResolvedValue(runPage([]))
})

/** the window mounted on the state that the tab has read */
function view(over: Partial<BackupOverview> = {}) {
  keepOverview(backupOverview(over))
  return mount(BackupState)
}
type W = ReturnType<typeof view>

/** text without the line breaks and the double spaces of the template */
const text = (e: { text(): string }) => e.text().replace(/\s+/g, ' ')
const facts = (w: W) =>
  w.findAll('.state-facts dt').map((dt, i) => [dt.text(), text(w.findAll('.state-facts dd')[i])])
const runButton = (w: W) => w.get('button.run')
/** what is written under the button: why it is disabled, then the result of the last run */
const reason = (w: W) => w.findAll('.run-reason').map((p) => p.text())
const result = (w: W) => w.findAll('.run-result').map(text)
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

describe('state of the backups', () => {
  it('gives the last backup with its trigger, then the next daily one and the next one during the game', () => {
    const w = view({
      lastRun: backupRun(1, { triggerType: 'GAME_STOP' }),
      nextGameAt: NEXT_GAME,
      nextDailyAt: NEXT_DAILY,
    })
    expect(w.get('h2.window-title').text()).toBe('Backup of the saves')
    expect(facts(w)).toEqual([
      ['Last backup:', '12/08/2026, 09:05 AM Game closed'],
      ['Next daily backup:', '12/08/2026, 10:00 PM'],
      ['Next backup during the game:', '12/08/2026, 09:35 AM'],
    ])
    expect(w.get('.state-facts .badge').classes()).toEqual(['badge', 'trigger-badge', 'game_stop'])
    expect(w.text()).not.toContain('Automatic backup disabled')
  })

  it('is translated into French', () => {
    store.status = { language: 'fr' } as Status
    const w = view({ lastRun: backupRun(1), nextGameAt: NEXT_GAME, nextDailyAt: NEXT_DAILY })
    expect(w.get('h2').text()).toBe('Backup des sauvegardes')
    expect(facts(w)).toEqual([
      ['Dernier backup :', '08/12/2026 09:05 Manuel'],
      ['Prochain backup quotidien :', '08/12/2026 22:00'],
      ['Prochain backup pendant le jeu :', '08/12/2026 09:35'],
    ])
    expect(runButton(w).text()).toBe('Faire un backup maintenant')
    expect(w.get('.open-folder').text()).toBe('Ouvrir le dossier des backups')
  })

  it('draws a floppy disk on "Back up now" and an open folder on "Open the backup folder"', () => {
    const icons = view().findAllComponents(ButtonIcon)
    expect(icons.map((i) => [i.element.parentElement!.textContent!.trim(), i.props('name')])).toEqual([
      ['Back up now', 'backUp'],
      ['Open the backup folder', 'openFolder'],
    ])
  })

  // the line of text that holds the button would leave 1 px under it
  it('keeps the button of the folder on the bottom of the window', () => {
    expect(source).toMatch(/\.open-folder \{\s*vertical-align: top;\s*\}/)
  })

  it('says that there is no backup yet, and names no next backup when none is planned', () => {
    const w = view()
    expect(facts(w)).toEqual([['Last backup:', 'No backup yet.']])
    expect(result(w)).toEqual([])
  })

  it.each([
    ['their box is not checked', { enabled: false }],
    ['no folder is set', { dir: '' }],
  ])('says that the automatic backups are disabled when %s, without a next backup', (_case, over) => {
    const w = view({ ...over, lastRun: backupRun(1), nextDailyAt: NEXT_DAILY, nextGameAt: NEXT_GAME })
    expect(facts(w).map(([label]) => label)).toEqual(['Last backup:'])
    expect(w.get('.automatic-off').text()).toBe('Automatic backup disabled')
  })

  it('gives no fact until the state is read', () => {
    const w = mount(BackupState)
    expect(w.find('.state-facts').exists()).toBe(false)
    expect(w.find('.automatic-off').exists()).toBe(false)
    expect(result(w)).toEqual([])
  })
})

describe('Back up now', () => {
  it('is a framed button, not the main one, and needs no reason when it is enabled', () => {
    const w = view()
    expect(runButton(w).text()).toBe('Back up now')
    expect(runButton(w).classes()).toEqual(['run'])
    expect(runButton(w).attributes('disabled')).toBeUndefined()
    expect(reason(w)).toEqual([])
  })

  it('stays enabled when the automatic backups are off', () => {
    expect(runButton(view({ enabled: false })).attributes('disabled')).toBeUndefined()
  })

  it.each([
    ['a backup is running', { running: true }, 'Backup in progress…'],
    ['no folder is set', { dir: '' }, 'No backup folder is set. Choose one in the Settings window.'],
  ])('is disabled when %s, with the reason under it', (_case, over, why) => {
    const w = view(over)
    expect(runButton(w).attributes('disabled')).toBe('')
    expect(reason(w)).toEqual([why])
  })

  it('is disabled until the state is read, with the reason under it', () => {
    const w = mount(BackupState)
    expect(runButton(w).attributes('disabled')).toBe('')
    expect(reason(w)).toEqual(['Loading…'])
  })

  it('in French, gives the reason of the missing folder', () => {
    store.status = { language: 'fr' } as Status
    expect(reason(view({ dir: '' }))).toEqual([
      'Aucun dossier des backups n’est réglé. Choisissez-en un dans la fenêtre Paramétrage.',
    ])
  })

  it('backs up, says so while it runs, then writes the copied files under the button, without a toast', async () => {
    const w = view({ lastRun: backupRun(1, { copiedFiles: 1 }) })
    let resolve!: (o: BackupOverview) => void
    const run = vi.spyOn(api, 'runBackup').mockReturnValue(new Promise((r) => (resolve = r)))
    await runButton(w).trigger('click')
    expect(run).toHaveBeenCalledOnce()
    expect(runButton(w).attributes('disabled')).toBe('')
    expect(reason(w)).toEqual(['Backup in progress…'])
    // the result of the previous run leaves at the start of the next one
    expect(result(w)).toEqual([])
    resolve(backupOverview({ lastRun: backupRun(2, { copiedFiles: 3 }) }))
    await flushPromises()
    expect(runButton(w).attributes('disabled')).toBeUndefined()
    expect(reason(w)).toEqual([])
    expect(result(w)).toEqual(['3 files copied to /backups'])
    expect(toasts()).toEqual([])
  })

  it('a refused run: the message of the backend in a toast, and the button is enabled again', async () => {
    const refusal = new ApiError(409, 'BACKUP_DELETION_RUNNING', 'A backup is being deleted.')
    vi.spyOn(api, 'runBackup').mockRejectedValue(refusal)
    const w = view()
    await runButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'A backup is being deleted.']])
    expect(runButton(w).attributes('disabled')).toBeUndefined()
    expect(result(w)).toEqual([])
  })
})

describe('result of the last run, under the button', () => {
  it('is written as soon as the state is read, without a click: it survives a reload of the page', () => {
    const lastRun = backupRun(1, { copiedFiles: 2, targetDirs: ['D:\\Backups\\20261208-ROTW'] })
    const w = view({ dir: 'D:\\Backups', lastRun })
    expect(result(w)).toEqual(['2 files copied to D:\\Backups'])
    expect(w.get('.run-result code').text()).toBe('D:\\Backups')
    expect(w.get('.run-result').classes()).toEqual(['run-result', 'copied'])
  })

  it.each([
    ['en', 'No change (19 files up to date)'],
    ['fr', 'Aucun changement (19 fichiers à jour)'],
  ])('in %s, a run that copied no file gives the sentence of the history, not in green', (language, line) => {
    store.status = { language } as Status
    const w = view({ lastRun: backupRun(1, { copiedFiles: 0, unchangedFiles: 19 }) })
    expect(result(w)).toEqual([line])
    expect(w.find('.run-result code').exists()).toBe(false)
    expect(w.get('.run-result').classes()).toEqual(['run-result'])
  })

  it('names the backup folder once, whatever the number of dated folders filled', () => {
    const targetDirs = ['ROTW', 'ROTW-HC', 'EXPANSION', 'EXPANSION-HC'].map((mode) => `/backups/20261208-${mode}`)
    const w = view({ lastRun: backupRun(1, { copiedFiles: 19, targetDirs }) })
    expect(result(w)).toEqual(['19 files copied to /backups'])
  })

  it.each([
    [
      'the run names no dated folder',
      { lastRun: backupRun(1, { copiedFiles: 2, targetDirs: [] }) },
      '2 files copied to —',
    ],
    ['no folder is set any more', { dir: '', lastRun: backupRun(1, { copiedFiles: 2 }) }, '2 files copied to —'],
  ])('writes a dash in place of the folder when %s', (_case, over, line) => {
    expect(result(view(over))).toEqual([line])
  })

  it.each([
    ['en', ['1 file copied to /b', '2 files copied to /b']],
    ['fr', ['1 fichier copié dans /b', '2 fichiers copiés dans /b']],
  ])('agrees with the number of copied files in %s', (language, texts) => {
    store.status = { language } as Status
    const written = [1, 2].flatMap((n) =>
      result(view({ dir: '/b', lastRun: backupRun(n, { copiedFiles: n }) })),
    )
    expect(written).toEqual(texts)
  })

  it('gives the error of a failed run in place of the copied files', () => {
    const w = view({ lastRun: backupRun(1, { copiedFiles: 1, error: 'C.d2s: locked' }) })
    expect(result(w)).toEqual(['C.d2s: locked'])
    expect(w.get('.run-result').classes()).toContain('error-text')
  })

  it('adds a git error, without a toast', async () => {
    const lastRun = backupRun(2, { copiedFiles: 1, gitStatus: 'ERROR', gitMessage: 'git push : rejected' })
    vi.spyOn(api, 'runBackup').mockResolvedValue(backupOverview({ lastRun }))
    const w = view()
    await runButton(w).trigger('click')
    await flushPromises()
    expect(result(w)).toEqual(['1 file copied to /backups', 'git push : rejected'])
    expect(w.findAll('.run-result')[1].classes()).toContain('error-text')
    expect(toasts()).toEqual([])
  })

  it('leaves out the remark of git that is not an error', () => {
    const git = { gitStatus: 'COMMITTED', gitMessage: 'No upstream branch: not pushed' } as const
    const lastRun = backupRun(1, { copiedFiles: 1, ...git })
    expect(result(view({ lastRun }))).toEqual(['1 file copied to /backups'])
  })
})

describe('opening of the backup folder', () => {
  const openButton = (w: W) => w.get('button.open-folder')

  it('opens the backup folder in the Explorer', async () => {
    const open = vi.spyOn(api, 'openBackupFolder').mockResolvedValue(undefined)
    const w = view()
    expect(openButton(w).text()).toBe('Open the backup folder')
    expect(openButton(w).classes()).not.toContain('ghost')
    expect(openButton(w).attributes('disabled')).toBeUndefined()
    expect(openButton(w).attributes('title')).toBeUndefined()
    await openButton(w).trigger('click')
    await flushPromises()
    expect(open).toHaveBeenCalledOnce()
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('a refused opening: the message of the backend, cleared by the next successful try', async () => {
    const open = vi
      .spyOn(api, 'openBackupFolder')
      .mockRejectedValueOnce(new ApiError(500, 'OPEN_FAILED', 'The Explorer could not be started.'))
      .mockResolvedValueOnce(undefined)
    const w = view()
    await openButton(w).trigger('click')
    await flushPromises()
    expect(w.get('.open-error.error-text').text()).toBe('The Explorer could not be started.')
    await openButton(w).trigger('click')
    await flushPromises()
    expect(open).toHaveBeenCalledTimes(2)
    expect(w.find('.open-error').exists()).toBe(false)
  })

  it('no folder set: the button is disabled and its tooltip says why', () => {
    const button = openButton(view({ dir: '', dirExists: false }))
    expect(button.attributes('disabled')).toBe('')
    expect(button.attributes('title')).toBe('No backup folder is set. Choose one in the Settings window.')
  })

  it('folder set but missing on the disk: the button is disabled and its tooltip names it', () => {
    const w = view({ dir: 'D:\\Backups', dirExists: false })
    expect(openButton(w).attributes('disabled')).toBe('')
    expect(openButton(w).attributes('title')).toBe('The backup folder D:\\Backups was not found on the disk.')
    // a backup creates the missing folder
    expect(runButton(w).attributes('disabled')).toBeUndefined()
  })

  it('stays enabled while the state cannot be read', () => {
    expect(openButton(mount(BackupState)).attributes('disabled')).toBeUndefined()
  })
})
