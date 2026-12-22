import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import {
  api,
  ApiError,
  type BackupOverview,
  type BackupRun,
  type GitRepo,
  type RunPage,
  type Settings,
  type Status,
} from '../api'
import { store } from '../store'
import { config } from '../config'
import { backups, newBackups } from '../backups'
import BackupSettings from './BackupSettings.vue'

/** default commit message served by the backend, in the language of the interface (English in these tests) */
const DEFAULT_MESSAGE = 'D2R backup of {date} at {time} ({trigger})'
/** the same one in French */
const DEFAULT_MESSAGE_FR = 'Sauvegarde D2R du {date} à {time} ({trigger})'
const NOW = new Date(2026, 11, 8, 9, 5, 7)
const NEXT_GAME = new Date(2026, 11, 8, 9, 35).getTime()
const NEXT_DAILY = new Date(2026, 11, 8, 22, 0).getTime()

function overview(gitRepo: Partial<GitRepo>): BackupOverview {
  return {
    enabled: true,
    dir: '/backups',
    onStartup: true,
    gameIntervalMinutes: 30,
    dailyTime: '22:00',
    git: false,
    gitMessage: DEFAULT_MESSAGE,
    defaultGitMessage: DEFAULT_MESSAGE,
    gitSshKey: '',
    keptCopies: 10,
    running: false,
    gameRunning: false,
    nextDailyAt: 0,
    nextGameAt: 0,
    lastRun: null,
    gitRepo: { gitFound: true, repo: null, branch: null, upstream: null, error: null, ...gitRepo },
    settingsVersion: 1,
    dirExists: true,
  }
}

function run(id: number, over: Partial<BackupRun> = {}): BackupRun {
  return {
    id,
    startedAt: new Date(2026, 11, 8, 9, 5).toISOString(),
    durationMs: 250,
    triggerType: 'MANUAL',
    sourceDir: '/saves',
    targetDirs: ['/backups/20261208-ROTW'],
    createdFolder: false,
    copiedFiles: 0,
    unchangedFiles: 5,
    copiedBytes: 0,
    failedFiles: 0,
    failures: over.error ? [over.error] : [],
    copiedNames: null,
    error: null,
    gitStatus: null,
    gitCommit: null,
    gitMessage: null,
    ...over,
  }
}
const pageOf = (items: BackupRun[], total = items.length, page = 0, size = 20): RunPage<BackupRun> => ({
  items,
  total,
  page,
  size,
})

let runs: MockInstance<typeof api.backupRuns>

enableAutoUnmount(afterEach)

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'Date'] })
  vi.setSystemTime(NOW)
  localStorage.clear()
  Object.assign(backups, newBackups())
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  runs = vi.spyOn(api, 'backupRuns').mockResolvedValue(pageOf([]))
  config.backup = null
  config.version = undefined
  vi.spyOn(api, 'settings')
})

afterEach(() => {
  vi.useRealTimers()
  // the settings come from the kept configuration: the sub-tab never reads those of the application again
  expect(api.settings).not.toHaveBeenCalled()
})

/** the sub-tab mounted: kept settings and state served by the API, both taken from `o` */
async function view(o: Partial<BackupOverview> = {}) {
  config.backup = { ...overview({}), ...o }
  config.version = 1
  vi.spyOn(api, 'backup').mockResolvedValue({ ...overview({}), ...o })
  const w = mount(BackupSettings)
  await flushPromises()
  return w
}
type W = Awaited<ReturnType<typeof view>>

const toasts = () => store.toasts.map((t) => [t.kind, t.text])
const stateLines = (w: W) => w.findAll('.state-line').map((s) => s.text())
const runButton = (w: W) => w.findAll('.actions button')[0]
const saveButton = (w: W) => w.findAll('.actions button')[1]
/** values of the form in the order of the page: checked or not for a box, the value otherwise */
const values = (w: W) =>
  w
    .findAll<HTMLInputElement | HTMLSelectElement>('form input, form select')
    .map((e) =>
      e.element instanceof HTMLInputElement && e.element.type === 'checkbox' ? e.element.checked : e.element.value,
    )
const rows = (w: W) => w.findAll('.history-row')

async function gitLine(gitRepo: Partial<GitRepo>) {
  const w = await view({ gitRepo: overview(gitRepo).gitRepo })
  const line = w.get('.git-repo')
  return { text: line.text(), classes: line.classes() }
}

describe('Settings sub-tab of the backups', () => {
  it('shows the title, the settings received and the next backups, in English', async () => {
    const w = await view({ nextGameAt: NEXT_GAME, nextDailyAt: NEXT_DAILY })
    expect(w.get('h2').text()).toBe('Backup of the saves')
    expect(w.get('.intro').text()).toBe(
      'Copies the saves of each game mode (archive folders included) into its own folder, named after the day and ' +
        'the mode (YYYYMMDD-ROTW, YYYYMMDD-EXPANSION, with -HC for hardcore). If that folder already exists, only ' +
        'new or modified files are copied. A character keeps a single copy in the backup of the day, the most ' +
        'recent one: its older copy in another folder is removed from it. Beyond the number of backups kept, the ' +
        'oldest dated backups of each game mode are deleted.',
    )
    expect(stateLines(w)).toEqual([
      'Next backup during the game: 12/08/2026, 09:35 AM',
      'Next daily backup: 12/08/2026, 10:00 PM',
    ])
    // enabled, folder, kept backups, startup, interval, daily, hour, minute, git, message, key
    expect(values(w)).toEqual([true, '/backups', '10', true, '30', true, '22', '00', false, DEFAULT_MESSAGE, ''])
    expect(w.get('.field small').text()).toBe(
      'Absolute path, outside the saves folder. Each backup goes into /backups/20261208-ROTW.',
    )
    expect(w.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual([undefined, undefined])
    expect(w.find('.time').classes()).not.toContain('off')
    expect(runButton(w).text()).toBe('Back up now')
    expect(runButton(w).attributes('disabled')).toBeUndefined()
    expect(saveButton(w).text()).toBe('Save')
    expect(w.get('.list-empty').text()).toBe('No backup yet.')
    expect(w.find('.pager').exists()).toBe(false)
  })

  it('announces only one of the two next backups, or none', async () => {
    expect(stateLines(await view({ nextDailyAt: NEXT_DAILY }))).toEqual(['Next daily backup: 12/08/2026, 10:00 PM'])
    expect(stateLines(await view())).toEqual([])
  })

  it('announces a running backup and disables “Back up now”', async () => {
    const w = await view({ running: true, nextDailyAt: NEXT_DAILY })
    expect(stateLines(w)).toEqual(['Backup in progress…'])
    expect(runButton(w).attributes('disabled')).toBe('')
  })

  it('announces the automatic backup as disabled when its box is not checked or no folder is set', async () => {
    const off = await view({ enabled: false, nextDailyAt: NEXT_DAILY })
    expect(stateLines(off)).toEqual(['Automatic backup disabled'])
    expect(off.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual(['', ''])
    expect(off.get('fieldset:nth-of-type(2) small').text()).toBe(
      'Only with automatic backups enabled (box at the top).',
    )
    await off.get('.check.main input').setValue(true)
    expect(off.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual([undefined, undefined])
    expect(off.text()).not.toContain('Only with automatic backups enabled')
    const noDir = await view({ dir: '' })
    expect(stateLines(noDir)).toEqual(['Automatic backup disabled'])
    expect(runButton(noDir).attributes('disabled')).toBe('')
    expect(noDir.get('.field code').text()).toBe('…/20261208-ROTW')
  })

  it('shows nothing and disables “Back up now” until the state is read', async () => {
    vi.spyOn(api, 'backup').mockReturnValue(new Promise(() => {}))
    const w = mount(BackupSettings)
    await flushPromises()
    expect(stateLines(w)).toEqual([])
    expect(w.get('.git-repo').text()).toBe('')
    expect(w.get('.git-repo').classes()).toContain('faint')
    expect(runButton(w).attributes('disabled')).toBe('')
  })

  it('shows the example of the folder of the day with the separator of the typed path', async () => {
    const w = await view({ dir: 'D:\\D2R Backups\\' })
    const code = () => w.get('.field code').text()
    expect(code()).toBe('D:\\D2R Backups\\20261208-ROTW')
    await w.get('input[type="text"]').setValue('E:/copies')
    expect(code()).toBe('E:/copies\\20261208-ROTW')
    await w.get('input[type="text"]').setValue('/mnt/d/copies//')
    expect(code()).toBe('/mnt/d/copies/20261208-ROTW')
  })

  it.each([
    [{ gameKind: 'rotw', hardcore: false }, '20261208-ROTW'],
    [{ gameKind: 'rotw', hardcore: true }, '20261208-ROTW-HC'],
    [{ gameKind: 'expansion', hardcore: false }, '20261208-EXPANSION'],
    [{ gameKind: 'expansion', hardcore: true }, '20261208-EXPANSION-HC'],
  ] as const)('the example shows the folder of the game mode shown (%o): %s', async (gameMode, folder) => {
    store.status = { language: 'en', gameMode } as Status
    expect((await view()).get('.field code').text()).toBe(`/backups/${folder}`)
  })

  it('the example follows a change of the game mode shown', async () => {
    const w = await view()
    store.status = { language: 'en', gameMode: { gameKind: 'expansion', hardcore: true } } as Status
    await flushPromises()
    expect(w.get('.field code').text()).toBe('/backups/20261208-EXPANSION-HC')
  })

  it('shows the daily backup off with its lists disabled on 22:00', async () => {
    const w = await view({ dailyTime: '' })
    expect(values(w).slice(5, 6)).toEqual([false])
    expect(values(w).slice(6, 8)).toEqual(['22', '00'])
    expect(w.get('.time').classes()).toContain('off')
    expect(w.findAll('.time select').map((s) => s.attributes('disabled'))).toEqual(['', ''])
    expect(w.findAll('.time select').map((s) => s.attributes('aria-label'))).toEqual(['Hour', 'Minute'])
  })

  it('pads a daily time read without a zero (7:05) and sends it after a change', async () => {
    const w = await view({ dailyTime: '7:05' })
    expect(values(w).slice(6, 8)).toEqual(['07', '05'])
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), dailyTime: '08:45' })
    const [hour, minute] = w.findAll('.time select')
    await hour.setValue('08')
    await minute.setValue('45')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ dailyTime: '08:45' }))
  })

  it('is translated into French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await view({
      git: true,
      gitMessage: DEFAULT_MESSAGE_FR,
      defaultGitMessage: DEFAULT_MESSAGE_FR,
      nextGameAt: NEXT_GAME,
    })
    expect(w.get('h2').text()).toBe('Backup des sauvegardes')
    expect(w.get('.intro').text()).toBe(
      "Copie les sauvegardes de chaque mode de jeu (dossiers d'archive compris) dans son propre dossier, au nom du " +
        'jour et du mode (AAAAMMJJ-ROTW, AAAAMMJJ-EXPANSION, avec -HC en hardcore). Si ce dossier existe déjà, ' +
        "seuls les fichiers nouveaux ou modifiés sont copiés. Un personnage ne garde qu'une copie dans le backup " +
        'du jour, la plus récente : son ancienne copie dans un autre dossier en est retirée. ' +
        'Au-delà du nombre de backups gardés, les plus anciens backups datés de chaque mode de jeu sont ' +
        'supprimés.',
    )
    expect(stateLines(w)).toEqual(['Prochain backup pendant le jeu : 08/12/2026 09:35'])
    expect(w.get('.msg-line + small').text()).toBe(
      '{date}, {time} et {trigger} sont remplacés. Vide : message par défaut. ' +
        'Exemple : Sauvegarde D2R du 08/12/2026 à 09:05:07 (Manuelle)',
    )
    expect(runButton(w).text()).toBe('Faire un backup maintenant')
    expect(w.text()).toContain('Faire un backup des sauvegardes automatiquement')
  })

  it('shows the error of the reading of the state; default form without a configuration', async () => {
    vi.spyOn(api, 'backup').mockRejectedValue(new ApiError(500, 'IO', 'Base indisponible'))
    const w = mount(BackupSettings)
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Base indisponible']])
    expect(values(w)).toEqual([false, '', '10', true, '30', true, '22', '00', false, '', ''])
    // configuration read afterwards (backend reached again): the form is filled
    config.backup = overview({})
    await flushPromises()
    expect(values(w)).toEqual([true, '/backups', '10', true, '30', true, '22', '00', false, DEFAULT_MESSAGE, ''])
  })

  it('fills the form from the kept configuration, not from the state read on mount', async () => {
    config.backup = { ...overview({}), dir: '/gardé' }
    const backup = vi.spyOn(api, 'backup').mockResolvedValue({ ...overview({}), dir: '/relu' })
    const w = mount(BackupSettings)
    await flushPromises()
    // a single call, for the state (last backup, git repository, next backups)
    expect(backup).toHaveBeenCalledOnce()
    expect(values(w)[1]).toBe('/gardé')
  })
})

describe('kept backups', () => {
  const kept = (w: W) => w.get<HTMLInputElement>('.kept input')

  it('a whole number, at least 0, with its visible help: count per game mode, deletion, 0', async () => {
    const w = await view({ keptCopies: 7 })
    expect(w.get('.kept .label').text()).toBe('Dated backups kept per game mode')
    expect(kept(w).element.value).toBe('7')
    expect(kept(w).attributes()).toMatchObject({ type: 'number', min: '0', step: '1' })
    expect(w.get('.kept small').text()).toBe(
      'Counted per game mode: each game mode keeps its most recent dated backups, up to this number. After each ' +
        'backup, the older ones are permanently deleted (not sent to the Recycle Bin). 0 = keep all backups.',
    )
  })

  it('is translated into French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await view()
    expect(w.get('.kept .label').text()).toBe('Backups datés gardés par mode de jeu')
    expect(w.get('.kept small').text()).toBe(
      'Décompte par mode de jeu : chaque mode de jeu garde ses backups datés les plus récents, jusqu’à ce ' +
        'nombre. Après chaque backup, les plus anciens sont supprimés définitivement (sans passer par la ' +
        'corbeille). 0 = garder tous les backups.',
    )
  })

  it('stays editable when the automatic backup is off (Back up now also deletes old backups)', async () => {
    const w = await view({ enabled: false })
    expect(kept(w).attributes('disabled')).toBeUndefined()
  })

  it('Save sends the number typed', async () => {
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), keptCopies: 3 })
    const w = await view()
    await kept(w).setValue('3')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ keptCopies: 3 }))
    expect(kept(w).element.value).toBe('3')
  })
})

describe('line of the git repository', () => {
  it('git not found: message in red (error)', async () => {
    const { text, classes } = await gitLine({ gitFound: false })
    expect(text).toBe('git command not found on the machine running the application.')
    expect(classes).toContain('error-text')
    expect(classes).not.toContain('faint')
  })

  it('error while detecting the repository: message in red', async () => {
    const { text, classes } = await gitLine({ error: 'fatal: dubious ownership' })
    expect(text).toBe('fatal: dubious ownership')
    expect(classes).toContain('error-text')
    expect(classes).not.toContain('faint')
  })

  it('folder outside a repository, without error: information in grey', async () => {
    const { text, classes } = await gitLine({})
    expect(text).toBe('The saves folder is not in a git repository.')
    expect(classes).toContain('faint')
    expect(classes).not.toContain('error-text')
  })

  it('usable repository: in green, with the branch and the remote branch', async () => {
    const { text, classes } = await gitLine({ repo: '/saves', branch: 'main', upstream: 'origin/main' })
    expect(text).toBe('Git repository: /saves, branch main · push to origin/main')
    expect(classes).toContain('ok')
    expect(classes).not.toContain('error-text')
  })

  it('repository without a branch (detached HEAD) nor a remote branch: commit only', async () => {
    const { text } = await gitLine({ repo: '/saves' })
    expect(text).toBe('Git repository: /saves, branch detached HEAD · no remote branch: commit only')
  })
})

describe('git box', () => {
  const gitBox = (w: W) => w.get<HTMLInputElement>('fieldset:nth-of-type(2) input[type="checkbox"]')

  it('is disabled without a repository while git is not checked', async () => {
    expect(gitBox(await view()).element.disabled).toBe(true)
  })

  it('can still be unchecked without a repository when git was checked', async () => {
    expect(gitBox(await view({ git: true })).element.disabled).toBe(false)
  })

  it('is usable when the folder is in a repository', async () => {
    const w = await view({ gitRepo: overview({ repo: '/saves' }).gitRepo })
    expect(gitBox(w).element.disabled).toBe(false)
    await gitBox(w).setValue(true)
    expect(w.get<HTMLInputElement>('.msg-line input').element.disabled).toBe(false)
  })
})

describe('commit message', () => {
  it('takes the default message served by the API (placeholder, button and example)', async () => {
    const english = 'D2R backup of {date} at {time} ({trigger})'
    const w = await view({ git: true, gitMessage: 'mon message', defaultGitMessage: english })
    const input = w.get<HTMLInputElement>('.msg-line input')
    expect(input.attributes('placeholder')).toBe(english)
    await w.get('.msg-line button').trigger('click')
    expect(input.element.value).toBe(english)
    expect(w.get('.msg-line button').attributes('disabled')).toBe('')
    await input.setValue('')
    expect(w.get('.msg-line + small').text()).toContain('Example: D2R backup of 08/12/2026 at 09:05:07 (Manual)')
  })

  it('“Default message” is a framed button (not “ghost”) that puts the default message back', async () => {
    const w = await view({ git: true, gitMessage: 'mon message' })
    const button = w.get('.msg-line button')
    expect(button.text()).toBe('Default message')
    expect(button.classes()).toEqual(['small'])
    expect(button.attributes('disabled')).toBeUndefined()
    const input = w.get<HTMLInputElement>('.msg-line input')
    expect(input.element.value).toBe('mon message')
    await button.trigger('click')
    expect(input.element.value).toBe(input.attributes('placeholder'))
    expect(button.attributes('disabled')).toBe('')
  })

  it('follows the default message of the answers of “Save” and “Back up now”', async () => {
    const w = await view({ git: true })
    const placeholder = () => w.get('.msg-line input').attributes('placeholder')
    vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), git: true, defaultGitMessage: 'après PUT' })
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(placeholder()).toBe('après PUT')
    vi.spyOn(api, 'runBackup').mockResolvedValue({ ...overview({}), defaultGitMessage: 'après copie', lastRun: run(1) })
    await runButton(w).trigger('click')
    await flushPromises()
    expect(placeholder()).toBe('après copie')
  })

  it('a field not edited follows, alone, the message of the configuration read again (language saved)', async () => {
    const w = await view({ git: true, gitMessage: 'ancien' })
    await w.get('input[type="text"]').setValue('/en/cours')
    config.backup = { ...overview({}), git: true, gitMessage: 'nouveau', dir: '/autre' }
    await flushPromises()
    expect(w.get<HTMLInputElement>('.msg-line input').element.value).toBe('nouveau')
    expect(values(w)[1]).toBe('/en/cours')
  })

  it('a text being typed is never overwritten by the message of the configuration read again', async () => {
    const w = await view({ git: true, gitMessage: 'ancien' })
    const input = w.get<HTMLInputElement>('.msg-line input')
    await input.setValue('mon message')
    config.backup = { ...overview({}), git: true, gitMessage: 'nouveau' }
    await flushPromises()
    expect(input.element.value).toBe('mon message')
  })

  it('neither the refresh nor “Back up now” changes the message of the field', async () => {
    const w = await view({ git: true, gitMessage: 'ancien' })
    vi.spyOn(api, 'backup').mockResolvedValue({ ...overview({}), git: true, gitMessage: 'relu' })
    vi.advanceTimersByTime(5000)
    await flushPromises()
    vi.spyOn(api, 'runBackup').mockResolvedValue({ ...overview({}), gitMessage: 'copie', lastRun: run(1) })
    await runButton(w).trigger('click')
    await flushPromises()
    expect(w.get<HTMLInputElement>('.msg-line input').element.value).toBe('ancien')
  })

  it('disables the message and its button when git is not checked', async () => {
    const w = await view({ gitMessage: 'mon message' })
    expect(w.get('.msg-line input').attributes('disabled')).toBe('')
    expect(w.get('.msg-line button').attributes('disabled')).toBe('')
    expect(w.findAll('.field.off')).toHaveLength(2)
  })

  it('shows the example of the message at the current date, of the default one when the field is empty', async () => {
    const w = await view({ git: true, gitMessage: 'D2R {trigger} {date}' })
    const example = () => w.get('.msg-line + small').text().replace(/^.*Example: /, '')
    expect(example()).toBe('D2R Manual 08/12/2026')
    await w.get('.msg-line input').setValue('   ')
    expect(example()).toBe('D2R backup of 08/12/2026 at 09:05:07 (Manual)')
  })
  it('in French, the example keeps the trigger as the backend writes it', async () => {
    store.status = { language: 'fr' } as Status
    const w = await view({ git: true, gitMessage: DEFAULT_MESSAGE_FR, defaultGitMessage: DEFAULT_MESSAGE_FR })
    expect(w.get('.msg-line + small').text()).toContain('(Manuelle)')
  })
})

describe('SSH key of the push', () => {
  it('shows the value received, with its label, its example and its help', async () => {
    const w = await view({ git: true, gitSshKey: 'C:\\keys\\id_ed25519' })
    const field = w.get('.ssh-key')
    expect(field.get('.label').text()).toBe('SSH key (push)')
    const input = field.get<HTMLInputElement>('input')
    expect(input.element.value).toBe('C:\\keys\\id_ed25519')
    expect(input.attributes('placeholder')).toBe('C:\\Users\\<you>\\.ssh\\id_ed25519')
    expect(input.attributes('spellcheck')).toBe('false')
    expect(input.element.disabled).toBe(false)
    expect(field.get('small').text()).toBe(
      'Path of the private key (without a passphrase) used for the push. '
        + 'Empty: SSH configuration of the account running the application.',
    )
  })

  it('is disabled when git is not checked', async () => {
    const w = await view({ git: false, gitSshKey: '' })
    expect(w.get<HTMLInputElement>('.ssh-key input').element.disabled).toBe(true)
  })

  it('Save sends the edited key', async () => {
    const w = await view({ git: true, gitSshKey: '' })
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), git: true, gitSshKey: '/k/id' })
    await w.get('.ssh-key input').setValue('  /k/id  ')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ git: true, gitSshKey: '/k/id' }))
    expect(w.get<HTMLInputElement>('.ssh-key input').element.value).toBe('/k/id')
  })
})

describe('saving of the settings', () => {
  it('sends the form, takes the values of the server and announces it', async () => {
    let resolve!: (o: BackupOverview) => void
    const save = vi.spyOn(api, 'saveBackup').mockReturnValue(new Promise((r) => (resolve = r)))
    const w = await view({ git: true })
    const inputs = w.findAll('form input')
    await inputs[1].setValue('  /mnt/d/copies  ')
    // empty: 0, all the backups kept
    await inputs[2].setValue('')
    await inputs[3].setValue(false)
    await inputs[4].setValue('')
    await inputs[5].setValue(false)
    await inputs[7].setValue('  Copie {date}  ')
    await w.get('form').trigger('submit')
    expect(save).toHaveBeenCalledWith({
      enabled: true,
      dir: '/mnt/d/copies',
      onStartup: false,
      gameIntervalMinutes: 0,
      dailyTime: '',
      git: true,
      gitMessage: 'Copie {date}',
      gitSshKey: '',
      keptCopies: 0,
      // version of the kept settings: refused if changed elsewhere since
      settingsVersion: 1,
    })
    expect(saveButton(w).attributes('disabled')).toBe('')
    resolve({
      ...overview({}),
      dir: '/mnt/d/copies',
      onStartup: false,
      gameIntervalMinutes: 0,
      dailyTime: '',
      git: true,
      gitMessage: 'Copie {date}',
      keptCopies: 0,
      nextGameAt: NEXT_GAME,
    })
    await flushPromises()
    expect(values(w)).toEqual([true, '/mnt/d/copies', '0', false, '0', false, '22', '00', true, 'Copie {date}', ''])
    // the answer replaces the kept configuration
    expect(config.backup).toEqual(expect.objectContaining({ dir: '/mnt/d/copies', gitMessage: 'Copie {date}' }))
    expect(stateLines(w)).toEqual(['Next backup during the game: 12/08/2026, 09:35 AM'])
    expect(toasts()).toEqual([['ok', 'Backup settings saved']])
    expect(saveButton(w).attributes('disabled')).toBeUndefined()
  })

  it('shows the error of the save and enables the button again', async () => {
    vi.spyOn(api, 'saveBackup').mockRejectedValue(new ApiError(400, 'BAD', 'Choose a backup folder'))
    const w = await view({ dir: '' })
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Choose a backup folder']])
    expect(saveButton(w).attributes('disabled')).toBeUndefined()
  })
})

describe('settings changed elsewhere', () => {
  it('refusal: the message is shown and the form takes the configuration read again', async () => {
    const message = 'Settings were changed elsewhere since this page read them: they were read again.'
    vi.spyOn(api, 'saveBackup').mockRejectedValue(new ApiError(409, 'SETTINGS_CHANGED', message))
    const w = await view()
    // read again: folder and message changed elsewhere
    vi.mocked(api.settings).mockResolvedValue({ settingsVersion: 2 } as Settings)
    const reread = { ...overview({}), dir: '/autres', gitMessage: 'Ailleurs', settingsVersion: 2 }
    vi.mocked(api.backup).mockResolvedValue(reread)
    const inputs = w.findAll('form input')
    await inputs[1].setValue('/mnt/d/copies')
    await inputs[4].setValue('5')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(toasts()).toEqual([['error', message]])
    expect(values(w)).toEqual([true, '/autres', '10', true, '30', true, '22', '00', false, 'Ailleurs', ''])
    expect(config.version).toBe(2)
    // read again by the kept configuration, because of the refusal: the only case where this sub-tab causes it
    vi.mocked(api.settings).mockClear()
  })
})

describe('Back up now', () => {
  it('backs up, goes back to the first page of the history and announces the copied files', async () => {
    runs.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    let resolve!: (o: BackupOverview) => void
    const copy = vi.spyOn(api, 'runBackup').mockReturnValue(new Promise((r) => (resolve = r)))
    await runButton(w).trigger('click')
    expect(copy).toHaveBeenCalledTimes(1)
    expect(runButton(w).text()).toBe('Backup in progress…')
    expect(runButton(w).attributes('disabled')).toBe('')
    const last = run(2, { copiedFiles: 3, copiedBytes: 1536, createdFolder: true })
    runs.mockResolvedValue(pageOf([last, run(1)], 46))
    resolve({ ...overview({}), lastRun: last })
    await flushPromises()
    expect(runs).toHaveBeenLastCalledWith(0, 20)
    expect(rows(w)).toHaveLength(2)
    expect(toasts()).toEqual([['ok', '3 files copied to /backups/20261208-ROTW']])
    expect(runButton(w).text()).toBe('Back up now')
    expect(runButton(w).attributes('disabled')).toBeUndefined()
  })

  it('names every filled folder, or a dash when no game mode had files', async () => {
    const both = run(2, { copiedFiles: 2, targetDirs: ['/backups/20261208-ROTW', '/backups/20261208-EXPANSION'] })
    const copy = vi.spyOn(api, 'runBackup').mockResolvedValue({ ...overview({}), lastRun: both })
    const w = await view()
    await runButton(w).trigger('click')
    await flushPromises()
    copy.mockResolvedValue({ ...overview({}), lastRun: run(3, { unchangedFiles: 0, targetDirs: [] }) })
    await runButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([
      ['ok', '2 files copied to /backups/20261208-ROTW, /backups/20261208-EXPANSION'],
      ['ok', '0 files copied to —'],
    ])
  })

  it.each([
    ['en', ['0 files copied to /b', '1 file copied to /b', '2 files copied to /b']],
    ['fr', ['0 fichier copié dans /b', '1 fichier copié dans /b', '2 fichiers copiés dans /b']],
  ])('agrees with the number of copied files in %s', async (language, texts) => {
    store.status = { language } as Status
    const copy = vi.spyOn(api, 'runBackup')
    const w = await view()
    for (const n of [0, 1, 2]) {
      copy.mockResolvedValue({ ...overview({}), lastRun: run(n + 2, { copiedFiles: n, targetDirs: ['/b'] }) })
      await runButton(w).trigger('click')
      await flushPromises()
    }
    expect(toasts()).toEqual(texts.map((t) => ['ok', t]))
  })

  it('shows the error of the backup', async () => {
    const last = run(2, { unchangedFiles: 0, error: 'Saves folder not found: /saves' })
    vi.spyOn(api, 'runBackup').mockResolvedValue({ ...overview({}), lastRun: last })
    const w = await view()
    await runButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Saves folder not found: /saves']])
  })

  it('also shows a git error in a toast', async () => {
    const last = run(2, { copiedFiles: 1, gitStatus: 'ERROR', gitMessage: 'git push : rejected' })
    vi.spyOn(api, 'runBackup').mockResolvedValue({ ...overview({}), lastRun: last })
    const w = await view()
    await runButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([
      ['ok', '1 file copied to /backups/20261208-ROTW'],
      ['error', 'git push : rejected'],
    ])
  })

  it('shows the error of the call and enables the button again', async () => {
    vi.spyOn(api, 'runBackup').mockRejectedValue(new ApiError(400, 'BAD', 'No backup folder configured'))
    const w = await view()
    await runButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'No backup folder configured']])
    expect(runButton(w).attributes('disabled')).toBeUndefined()
  })
})

describe('history', () => {
  it('stays in its own window, under the one of the settings', async () => {
    runs.mockResolvedValue(pageOf([run(1), run(2)], 45))
    const w = await view()
    expect(w.findAll('.window').map((f) => f.get('h2').text())).toEqual(['Backup of the saves', 'History'])
    expect(w.findAll('.history .history-row')).toHaveLength(2)
  })

  it('takes the remembered page size, or 20 when it is unreadable', async () => {
    localStorage.setItem('d2r.backupPageSize', '50')
    // the size is read once, when the interface is loaded
    Object.assign(backups, newBackups())
    await view()
    expect(runs).toHaveBeenLastCalledWith(0, 50)
    localStorage.setItem('d2r.backupPageSize', 'abc')
    Object.assign(backups, newBackups())
    await view()
    expect(runs).toHaveBeenLastCalledWith(0, 20)
  })
})

describe('refresh', () => {
  it('reads the state and the history every 5 s without touching the form, and stops when unmounted', async () => {
    const w = await view()
    const backup = vi.mocked(api.backup)
    expect(backup).toHaveBeenCalledTimes(1)
    await w.get('input[type="text"]').setValue('/en/cours')
    backup.mockResolvedValue({ ...overview({}), dir: '/autre', running: true })
    runs.mockResolvedValue(pageOf([run(8)]))
    vi.advanceTimersByTime(5000)
    await flushPromises()
    expect(backup).toHaveBeenCalledTimes(2)
    expect(stateLines(w)).toEqual(['Backup in progress…'])
    expect(rows(w)).toHaveLength(1)
    expect(values(w)[1]).toBe('/en/cours')
    backup.mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    vi.advanceTimersByTime(5000)
    await flushPromises()
    expect(backup).toHaveBeenCalledTimes(3)
    expect(toasts()).toEqual([])
    expect(stateLines(w)).toEqual(['Backup in progress…'])
    w.unmount()
    vi.advanceTimersByTime(20000)
    expect(backup).toHaveBeenCalledTimes(3)
  })

  it('stops when the tab is hidden and starts again at once when it comes back', async () => {
    config.backup = overview({})
    const backup = vi.spyOn(api, 'backup').mockResolvedValue(overview({}))
    const Host = {
      components: { BackupSettings },
      data: () => ({ show: true }),
      template: '<KeepAlive><BackupSettings v-if="show" /></KeepAlive>',
    }
    const host = mount(Host)
    await flushPromises()
    expect(backup).toHaveBeenCalledTimes(1)
    const vm = host.vm as unknown as { show: boolean }
    vm.show = false
    await flushPromises()
    vi.advanceTimersByTime(20000)
    expect(backup).toHaveBeenCalledTimes(1)
    vm.show = true
    await flushPromises()
    expect(backup).toHaveBeenCalledTimes(2)
    vi.advanceTimersByTime(5000)
    expect(backup).toHaveBeenCalledTimes(3)
    host.unmount()
    vi.advanceTimersByTime(20000)
    expect(backup).toHaveBeenCalledTimes(3)
  })
})
