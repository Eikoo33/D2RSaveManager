import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import {
  api,
  ApiError,
  type BackupOverview,
  type GitRepo,
  type Settings,
  type Status,
} from '../api'
import { store } from '../store'
import { config } from '../config'
import { backups, newBackups } from '../backups'
import { backupOverview, backupRun, DEFAULT_MESSAGE, runPage } from '../backups.fixture'
import BackupSettings from './BackupSettings.vue'

/** default commit message served by the backend when the interface is in French */
const DEFAULT_MESSAGE_FR = 'Sauvegarde D2R du {date} à {time} ({trigger})'
const NOW = new Date(2026, 11, 8, 9, 5, 7)
const NEXT_DAILY = new Date(2026, 11, 8, 22, 0).getTime()

/** state of the backups with this git repository, the fields not given being those of a folder outside a repository */
const overview = (gitRepo: Partial<GitRepo>): BackupOverview =>
  backupOverview({ gitRepo: { ...backupOverview().gitRepo, ...gitRepo } })

let runs: MockInstance<typeof api.backupRuns>

enableAutoUnmount(afterEach)

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'Date'] })
  vi.setSystemTime(NOW)
  localStorage.clear()
  Object.assign(backups, newBackups())
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  runs = vi.spyOn(api, 'backupRuns').mockResolvedValue(runPage([]))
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
/** facts of the state window: the label and the value of each */
const facts = (w: W) =>
  w.findAll('.state-facts dt').map((dt, i) => [dt.text(), w.findAll('.state-facts dd')[i].text()])
const runButton = (w: W) => w.get('.state button.run')
const saveButton = (w: W) => w.get('form button[type="submit"]')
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
  it('shows the state window, then the title, the introduction and the settings received, in English', async () => {
    const w = await view({ nextDailyAt: NEXT_DAILY })
    expect(facts(w)).toEqual([
      ['Last backup:', 'No backup yet.'],
      ['Next daily backup:', '12/08/2026, 10:00 PM'],
    ])
    expect(w.get('.card h2').text()).toBe('Settings')
    expect(w.get('.intro').text()).toBe(
      'Copies the saves of each game mode (archive folders included) into its own folder, named after the day and ' +
        'the mode (YYYYMMDD-ROTW, YYYYMMDD-EXPANSION, with -HC for hardcore). If that folder already exists, only ' +
        'new or modified files are copied. A character keeps a single copy in the backup of the day, the most ' +
        'recent one: its older copy in another folder is removed from it. Beyond the number of backups kept, the ' +
        'oldest dated backups of each game mode are deleted.',
    )
    // enabled, folder, kept backups, startup, interval, daily, hour, minute, git, message, key
    expect(values(w)).toEqual([true, '/backups', '10', true, '30', true, '22', '00', false, DEFAULT_MESSAGE, ''])
    expect(w.get('.field small').text()).toBe(
      'Absolute path, outside the saves folder. Each backup goes into /backups/20261208-ROTW.',
    )
    expect(w.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual([undefined, undefined])
    expect(w.find('.time').classes()).not.toContain('off')
    // Save is the main button of the tab, alone at the foot of the form
    expect(w.findAll('button.primary').map((b) => b.text())).toEqual(['Save'])
    expect(w.findAll('.actions button')).toHaveLength(1)
    expect(w.get('.list-empty').text()).toBe('No backup yet.')
    expect(w.find('.pager').exists()).toBe(false)
  })

  it('disables the “When” and “Git” blocks while the box of the automatic backup is not checked', async () => {
    const off = await view({ enabled: false })
    expect(off.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual(['', ''])
    expect(off.get('fieldset:nth-of-type(2) small').text()).toBe(
      'Only with automatic backups enabled (box at the top).',
    )
    await off.get('.check.main input').setValue(true)
    expect(off.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual([undefined, undefined])
    expect(off.text()).not.toContain('Only with automatic backups enabled')
  })

  it('shows the example of the folder of the day without its parent when no folder is typed', async () => {
    expect((await view({ dir: '' })).get('.field code').text()).toBe('…/20261208-ROTW')
  })

  it('shows no git repository until the state is read', async () => {
    vi.spyOn(api, 'backup').mockReturnValue(new Promise(() => {}))
    const w = mount(BackupSettings)
    await flushPromises()
    expect(w.get('.git-repo').text()).toBe('')
    expect(w.get('.git-repo').classes()).toContain('faint')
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
    })
    expect(w.get('.card h2').text()).toBe('Paramétrage')
    expect(w.get('.intro').text()).toBe(
      "Copie les sauvegardes de chaque mode de jeu (dossiers d'archive compris) dans son propre dossier, au nom du " +
        'jour et du mode (AAAAMMJJ-ROTW, AAAAMMJJ-EXPANSION, avec -HC en hardcore). Si ce dossier existe déjà, ' +
        "seuls les fichiers nouveaux ou modifiés sont copiés. Un personnage ne garde qu'une copie dans le backup " +
        'du jour, la plus récente : son ancienne copie dans un autre dossier en est retirée. ' +
        'Au-delà du nombre de backups gardés, les plus anciens backups datés de chaque mode de jeu sont ' +
        'supprimés.',
    )
    expect(w.get('.msg-line + small').text()).toBe(
      '{date}, {time} et {trigger} sont remplacés. Vide : message par défaut. ' +
        'Exemple : Sauvegarde D2R du 08/12/2026 à 09:05:07 (Manuelle)',
    )
    expect(w.text()).toContain('Faire un backup des sauvegardes automatiquement')
  })

  it('shows the error of the reading of the state; default form without a configuration', async () => {
    vi.spyOn(api, 'backup').mockRejectedValue(new ApiError(500, 'IO', 'Server unavailable'))
    const w = mount(BackupSettings)
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Server unavailable']])
    expect(values(w)).toEqual([false, '', '10', true, '30', true, '22', '00', false, '', ''])
    // configuration read afterwards (backend reached again): the form is filled
    config.backup = overview({})
    await flushPromises()
    expect(values(w)).toEqual([true, '/backups', '10', true, '30', true, '22', '00', false, DEFAULT_MESSAGE, ''])
  })

  it('fills the form from the kept configuration, not from the state read on mount', async () => {
    config.backup = { ...overview({}), dir: '/kept' }
    const backup = vi.spyOn(api, 'backup').mockResolvedValue({ ...overview({}), dir: '/read/again' })
    const w = mount(BackupSettings)
    await flushPromises()
    // a single call, for the state (last backup, git repository, next backups)
    expect(backup).toHaveBeenCalledOnce()
    expect(values(w)[1]).toBe('/kept')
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
    const w = await view({ git: true, gitMessage: 'my message', defaultGitMessage: english })
    const input = w.get<HTMLInputElement>('.msg-line input')
    expect(input.attributes('placeholder')).toBe(english)
    await w.get('.msg-line button').trigger('click')
    expect(input.element.value).toBe(english)
    expect(w.get('.msg-line button').attributes('disabled')).toBe('')
    await input.setValue('')
    expect(w.get('.msg-line + small').text()).toContain('Example: D2R backup of 08/12/2026 at 09:05:07 (Manual)')
  })

  it('“Default message” is a framed button (not “ghost”) that puts the default message back', async () => {
    const w = await view({ git: true, gitMessage: 'my message' })
    const button = w.get('.msg-line button')
    expect(button.text()).toBe('Default message')
    expect(button.classes()).toEqual(['small'])
    expect(button.attributes('disabled')).toBeUndefined()
    const input = w.get<HTMLInputElement>('.msg-line input')
    expect(input.element.value).toBe('my message')
    await button.trigger('click')
    expect(input.element.value).toBe(input.attributes('placeholder'))
    expect(button.attributes('disabled')).toBe('')
  })

  it('follows the default message of the answers of “Save” and “Back up now”', async () => {
    const w = await view({ git: true })
    const placeholder = () => w.get('.msg-line input').attributes('placeholder')
    vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), git: true, defaultGitMessage: 'after the save' })
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(placeholder()).toBe('after the save')
    const answer = { ...overview({}), defaultGitMessage: 'after the backup', lastRun: backupRun(1) }
    vi.spyOn(api, 'runBackup').mockResolvedValue(answer)
    await runButton(w).trigger('click')
    await flushPromises()
    expect(placeholder()).toBe('after the backup')
  })

  it('a field not edited follows, alone, the message of the configuration read again (language saved)', async () => {
    const w = await view({ git: true, gitMessage: 'old one' })
    await w.get('input[type="text"]').setValue('/being/typed')
    config.backup = { ...overview({}), git: true, gitMessage: 'new one', dir: '/other' }
    await flushPromises()
    expect(w.get<HTMLInputElement>('.msg-line input').element.value).toBe('new one')
    expect(values(w)[1]).toBe('/being/typed')
  })

  it('a text being typed is never overwritten by the message of the configuration read again', async () => {
    const w = await view({ git: true, gitMessage: 'old one' })
    const input = w.get<HTMLInputElement>('.msg-line input')
    await input.setValue('my message')
    config.backup = { ...overview({}), git: true, gitMessage: 'new one' }
    await flushPromises()
    expect(input.element.value).toBe('my message')
  })

  it('neither the refresh nor “Back up now” changes the message of the field', async () => {
    const w = await view({ git: true, gitMessage: 'old one' })
    vi.spyOn(api, 'backup').mockResolvedValue({ ...overview({}), git: true, gitMessage: 'read again' })
    vi.advanceTimersByTime(5000)
    await flushPromises()
    vi.spyOn(api, 'runBackup').mockResolvedValue({ ...overview({}), gitMessage: 'copied', lastRun: backupRun(1) })
    await runButton(w).trigger('click')
    await flushPromises()
    expect(w.get<HTMLInputElement>('.msg-line input').element.value).toBe('old one')
  })

  it('disables the message and its button when git is not checked', async () => {
    const w = await view({ gitMessage: 'my message' })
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
    await inputs[7].setValue('  Copy {date}  ')
    await w.get('form').trigger('submit')
    expect(save).toHaveBeenCalledWith({
      enabled: true,
      dir: '/mnt/d/copies',
      onStartup: false,
      gameIntervalMinutes: 0,
      dailyTime: '',
      git: true,
      gitMessage: 'Copy {date}',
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
      gitMessage: 'Copy {date}',
      keptCopies: 0,
      nextDailyAt: NEXT_DAILY,
    })
    await flushPromises()
    expect(values(w)).toEqual([true, '/mnt/d/copies', '0', false, '0', false, '22', '00', true, 'Copy {date}', ''])
    // the answer replaces the kept configuration
    expect(config.backup).toEqual(expect.objectContaining({ dir: '/mnt/d/copies', gitMessage: 'Copy {date}' }))
    // … and the state window follows it
    expect(facts(w)[1]).toEqual(['Next daily backup:', '12/08/2026, 10:00 PM'])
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
    const reread = { ...overview({}), dir: '/others', gitMessage: 'Elsewhere', settingsVersion: 2 }
    vi.mocked(api.backup).mockResolvedValue(reread)
    const inputs = w.findAll('form input')
    await inputs[1].setValue('/mnt/d/copies')
    await inputs[4].setValue('5')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(toasts()).toEqual([['error', message]])
    expect(values(w)).toEqual([true, '/others', '10', true, '30', true, '22', '00', false, 'Elsewhere', ''])
    expect(config.version).toBe(2)
    // read again by the kept configuration, because of the refusal: the only case where this sub-tab causes it
    vi.mocked(api.settings).mockClear()
  })
})

describe('Back up now', () => {
  it('goes back to the first page of the history', async () => {
    runs.mockResolvedValue(runPage([backupRun(1)], 45))
    const w = await view()
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    const last = backupRun(2, { copiedFiles: 3 })
    vi.spyOn(api, 'runBackup').mockResolvedValue({ ...overview({}), lastRun: last })
    runs.mockResolvedValue(runPage([last, backupRun(1)], 46))
    await runButton(w).trigger('click')
    await flushPromises()
    expect(runs).toHaveBeenLastCalledWith(0, 20)
    expect(rows(w)).toHaveLength(2)
  })
})

describe('history', () => {
  it('stays in its own window, under the ones of the state and of the settings', async () => {
    runs.mockResolvedValue(runPage([backupRun(1), backupRun(2)], 45))
    const w = await view()
    expect(w.findAll('.window').map((f) => f.get('h2').text())).toEqual(['Backup of the saves', 'Settings', 'History'])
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
    await w.get('input[type="text"]').setValue('/being/typed')
    backup.mockResolvedValue({ ...overview({}), dir: '/other', running: true })
    runs.mockResolvedValue(runPage([backupRun(8)]))
    vi.advanceTimersByTime(5000)
    await flushPromises()
    expect(backup).toHaveBeenCalledTimes(2)
    expect(w.get('.run-reason').text()).toBe('Backup in progress…')
    expect(rows(w)).toHaveLength(1)
    expect(values(w)[1]).toBe('/being/typed')
    backup.mockRejectedValue(new ApiError(0, 'OFFLINE', 'offline'))
    vi.advanceTimersByTime(5000)
    await flushPromises()
    expect(backup).toHaveBeenCalledTimes(3)
    expect(toasts()).toEqual([])
    expect(w.get('.run-reason').text()).toBe('Backup in progress…')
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
