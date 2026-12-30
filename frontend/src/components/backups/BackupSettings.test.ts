import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BackupOverview,
  type GitRepo,
  type Settings,
  type Status,
} from '../../api'
import { dialog } from '../../dialogs'
import { store } from '../../store'
import { config } from '../../config'
import { backups, keepOverview, newBackups } from '../../backups'
import { backupOverview, DEFAULT_MESSAGE } from '../../backups.fixture'
import ButtonIcon from '../common/ButtonIcon.vue'
import BackupSettings from './BackupSettings.vue'
import source from './BackupSettings.vue?raw'

/** default commit message served by the backend when the interface is in French */
const DEFAULT_MESSAGE_FR = 'Sauvegarde D2R du {date} à {time} ({trigger})'
const NOW = new Date(2026, 11, 8, 9, 5, 7)

/** state of the backups with this git repository, the fields not given being those of a folder outside a repository */
const overview = (gitRepo: Partial<GitRepo>): BackupOverview =>
  backupOverview({ gitRepo: { ...backupOverview().gitRepo, ...gitRepo } })

enableAutoUnmount(afterEach)

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] })
  vi.setSystemTime(NOW)
  localStorage.clear()
  Object.assign(backups, newBackups())
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  dialog.current = null
  config.backup = null
  config.version = undefined
  vi.spyOn(api, 'settings')
  vi.spyOn(api, 'backup')
})

afterEach(() => {
  vi.useRealTimers()
  // the settings come from the kept configuration, the state from the tab: this window reads neither
  expect(api.settings).not.toHaveBeenCalled()
  expect(api.backup).not.toHaveBeenCalled()
})

/** the window mounted: kept settings and state read by the tab, both taken from `o` */
async function view(o: Partial<BackupOverview> = {}) {
  config.backup = { ...overview({}), ...o }
  config.version = 1
  keepOverview({ ...overview({}), ...o })
  const w = mount(BackupSettings)
  await flushPromises()
  return w
}
type W = Pick<Awaited<ReturnType<typeof view>>, 'get' | 'find' | 'findAll' | 'text'>

const toasts = () => store.toasts.map((t) => [t.kind, t.text])
const saveButton = (w: W) => w.get('.window-foot button[type="submit"]')
const mark = (w: W) => w.find('.window-foot .unsaved')
const introLine = (w: W) => w.get('.window-body > :first-child button.intro-line')
const folder = (w: W) => w.get<HTMLInputElement>('form input[type="text"]')
/** values of the form in the order of the page: checked or not for a box, the value otherwise */
const values = (w: W) =>
  w
    .findAll<HTMLInputElement | HTMLSelectElement>('form input, form select')
    .map((e) =>
      e.element instanceof HTMLInputElement && e.element.type === 'checkbox' ? e.element.checked : e.element.value,
    )

async function gitLine(gitRepo: Partial<GitRepo>) {
  const w = await view({ gitRepo: overview(gitRepo).gitRepo })
  const line = w.get('.git-repo')
  return { text: line.text(), classes: line.classes() }
}

describe('Settings window of the backups', () => {
  it('shows its title, the introduction and the settings received, in English', { tags: ['component'] }, async () => {
    const w = await view()
    expect(w.get('h2.window-title').text()).toBe('Settings')
    await introLine(w).trigger('click')
    expect(w.get('.intro').text()).toBe(
      'Copies the saves of each game mode (archive folders included) into its own folder, named after the day and ' +
        'the mode (YYYYMMDD-ROTW, YYYYMMDD-EXPANSION, with -HC for hardcore). If that folder already exists, only ' +
        'new or modified files are copied. A character keeps a single copy in the backup of the day, the most ' +
        'recent one: its older copy in another folder is removed from it. Beyond the number of backups kept, the ' +
        'oldest dated backups of each game mode are deleted.',
    )
    // enabled, folder, kept backups, startup, interval, daily, hour, minute, git, message, key
    expect(values(w)).toEqual([true, '/backups', '10', true, '30', true, '22', '00', false, DEFAULT_MESSAGE, ''])
    expect(w.get('.form-field .field-hint').text()).toBe(
      'Absolute path, outside the saves folder. Each backup goes into /backups/20261208-ROTW.',
    )
    expect(w.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual([undefined, undefined])
    // Save is the main button of the tab, alone in the foot of the window: it stays visible while the form scrolls
    expect(w.findAll('button.primary').map((b) => b.text())).toEqual(['Save'])
    expect(w.findAll('.window-foot button')).toHaveLength(1)
    expect(w.find('.window-body .window-foot').exists()).toBe(false)
    expect(saveButton(w).attributes('form')).toBe(w.get('form').attributes('id'))
  })

  it('disables the “When” and “Git” blocks while the box of the automatic backup is not checked', {
    tags: ['component'],
  }, async () => {
    const off = await view({ enabled: false })
    expect(off.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual(['', ''])
    // the reason, first line of each block
    expect(off.findAll('fieldset').map((f) => f.get('legend + *').text())).toEqual([
      'Automatic backups are off.',
      'Automatic backups are off.',
    ])
    await off.get('.check.main input').setValue(true)
    expect(off.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual([undefined, undefined])
    expect(off.text()).not.toContain('Automatic backups are off.')
  })

  it('gives the reason of the disabled blocks in French', { tags: ['component'] }, async () => {
    store.status = { language: 'fr' } as Status
    const w = await view({ enabled: false })
    expect(w.findAll('fieldset .block-off').map((e) => e.text())).toEqual([
      'Les backups automatiques sont désactivés.',
      'Les backups automatiques sont désactivés.',
    ])
  })

  it('dims the controls of a disabled block only: its texts stay readable', { tags: ['integration'] }, () => {
    const dimmed = [...source.matchAll(/\n([^\n{}]+) \{[^}]*opacity:/g)].map(([, selector]) => selector)
    expect(dimmed).toEqual([':is(input, select):disabled'])
  })

  it('shows the example of the folder of the day without its parent when no folder is typed', {
    tags: ['component'],
  }, async () => {
    expect((await view({ dir: '' })).get('.form-field code').text()).toBe('…/20261208-ROTW')
  })

  it('shows no git repository until the state is read', { tags: ['component'] }, async () => {
    const w = mount(BackupSettings)
    expect(w.get('.git-repo').text()).toBe('')
  })

  it('shows the example of the folder of the day with the separator of the typed path', {
    tags: ['component'],
  }, async () => {
    const w = await view({ dir: 'D:\\D2R Backups\\' })
    const code = () => w.get('.form-field code').text()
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
  ] as const)('the example shows the folder of the game mode shown (%o): %s', {
    tags: ['component'],
  }, async (gameMode, folder) => {
    store.status = { language: 'en', gameMode } as Status
    expect((await view()).get('.form-field code').text()).toBe(`/backups/${folder}`)
  })

  it('the example follows a change of the game mode shown', { tags: ['component'] }, async () => {
    const w = await view()
    store.status = { language: 'en', gameMode: { gameKind: 'expansion', hardcore: true } } as Status
    await flushPromises()
    expect(w.get('.form-field code').text()).toBe('/backups/20261208-EXPANSION-HC')
  })

  it('shows the daily backup off with its lists disabled on 22:00', { tags: ['component'] }, async () => {
    const w = await view({ dailyTime: '' })
    expect(values(w).slice(5, 6)).toEqual([false])
    expect(values(w).slice(6, 8)).toEqual(['22', '00'])
    expect(w.findAll('.time select').map((s) => s.attributes('disabled'))).toEqual(['', ''])
    expect(w.findAll('.time select').map((s) => s.attributes('aria-label'))).toEqual(['Hour', 'Minute'])
  })

  it('pads a daily time read without a zero (7:05) and sends it after a change', { tags: ['component'] }, async () => {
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

  it('is translated into French', { tags: ['component'] }, async () => {
    store.status = { language: 'fr' } as Status
    const w = await view({
      git: true,
      gitMessage: DEFAULT_MESSAGE_FR,
      defaultGitMessage: DEFAULT_MESSAGE_FR,
    })
    expect(w.get('h2.window-title').text()).toBe('Paramétrage')
    await introLine(w).trigger('click')
    expect(w.get('.intro').text()).toBe(
      "Copie les sauvegardes de chaque mode de jeu (dossiers d'archive compris) dans son propre dossier, au nom du " +
        'jour et du mode (AAAAMMJJ-ROTW, AAAAMMJJ-EXPANSION, avec -HC en hardcore). Si ce dossier existe déjà, ' +
        "seuls les fichiers nouveaux ou modifiés sont copiés. Un personnage ne garde qu'une copie dans le backup " +
        'du jour, la plus récente : son ancienne copie dans un autre dossier en est retirée. ' +
        'Au-delà du nombre de backups gardés, les plus anciens backups datés de chaque mode de jeu sont ' +
        'supprimés.',
    )
    expect(w.get('.msg-line + .field-hint').text()).toBe(
      '{date}, {time} et {trigger} sont remplacés. Vide : message par défaut. ' +
        'Exemple : Sauvegarde D2R du 08/12/2026 à 09:05:07 (Manuelle)',
    )
    expect(w.text()).toContain('Faire un backup des sauvegardes automatiquement')
  })

  it('keeps its default values until the settings are read', { tags: ['component'] }, async () => {
    const w = mount(BackupSettings)
    expect(values(w)).toEqual([false, '', '10', true, '30', true, '22', '00', false, '', ''])
    // configuration read afterwards (backend reached again): the form is filled
    config.backup = overview({})
    await flushPromises()
    expect(values(w)).toEqual([true, '/backups', '10', true, '30', true, '22', '00', false, DEFAULT_MESSAGE, ''])
  })

  it('fills the form from the kept configuration, not from the state that the tab has read', {
    tags: ['component'],
  }, () => {
    config.backup = { ...overview({}), dir: '/kept' }
    keepOverview({ ...overview({}), dir: '/read/again' })
    expect(values(mount(BackupSettings))[1]).toBe('/kept')
  })
})

describe('introduction', { tags: ['component'] }, () => {
  it('is folded behind one line at the top of the window, which unfolds it', async () => {
    const w = await view()
    expect(introLine(w).text()).toBe('How the backups work')
    expect(introLine(w).attributes('aria-expanded')).toBe('false')
    expect(w.find('.intro').exists()).toBe(false)
    await introLine(w).trigger('click')
    expect(introLine(w).attributes('aria-expanded')).toBe('true')
    expect(w.get('.intro').text()).toContain('Copies the saves of each game mode')
  })

  it('is kept unfolded, then folded, by the browser', async () => {
    await introLine(await view()).trigger('click')
    const again = await view()
    expect(again.find('.intro').exists()).toBe(true)
    await introLine(again).trigger('click')
    expect((await view()).find('.intro').exists()).toBe(false)
  })

  it('is translated into French', async () => {
    store.status = { language: 'fr' } as Status
    expect(introLine(await view()).text()).toBe('Comment fonctionnent les backups')
  })
})

describe('kept backups', { tags: ['component'] }, () => {
  const kept = (w: W) => w.get<HTMLInputElement>('.kept input')
  /** types the number of kept backups, then submits the form */
  async function submitKept(w: W, n: string) {
    await kept(w).setValue(n)
    await w.get('form').trigger('submit')
    await flushPromises()
  }

  it('a whole number, at least 0, with its visible help: count per game mode, deletion, 0', async () => {
    const w = await view({ keptCopies: 7 })
    expect(w.get('.kept .field-label').text()).toBe('Dated backups kept per game mode')
    expect(kept(w).element.value).toBe('7')
    expect(kept(w).attributes()).toMatchObject({ type: 'number', min: '0', step: '1' })
    expect(w.get('.kept .field-hint').text()).toBe(
      'Counted per game mode: each game mode keeps its most recent dated backups, up to this number. After each ' +
        'backup, the older ones are permanently deleted (not sent to the Recycle Bin). 0 = keep all backups.',
    )
  })

  it('is translated into French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await view()
    expect(w.get('.kept .field-label').text()).toBe('Backups datés gardés par mode de jeu')
    expect(w.get('.kept .field-hint').text()).toBe(
      'Décompte par mode de jeu : chaque mode de jeu garde ses backups datés les plus récents, jusqu’à ce ' +
        'nombre. Après chaque backup, les plus anciens sont supprimés définitivement (sans passer par la ' +
        'corbeille). 0 = garder tous les backups.',
    )
  })

  it('brings out the sentence about the permanent deletion', async () => {
    expect((await view()).get('.kept .field-hint strong').text()).toBe(
      'After each backup, the older ones are permanently deleted (not sent to the Recycle Bin).',
    )
    store.status = { language: 'fr' } as Status
    expect((await view()).get('.kept .field-hint strong').text()).toBe(
      'Après chaque backup, les plus anciens sont supprimés définitivement (sans passer par la corbeille).',
    )
  })

  it('stays editable when the automatic backup is off (Back up now also deletes old backups)', async () => {
    const w = await view({ enabled: false })
    expect(kept(w).attributes('disabled')).toBeUndefined()
  })

  it('Save sends the number typed', async () => {
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), keptCopies: 3 })
    const w = await view()
    await submitKept(w, '3')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ keptCopies: 3 }))
    expect(kept(w).element.value).toBe('3')
  })

  it('a lower number is saved only after a confirmation, whose button is the dangerous one', async () => {
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue(overview({}))
    await submitKept(await view(), '3')
    expect(dialog.current).toMatchObject({
      kind: 'confirm',
      title: 'Keep fewer dated backups?',
      message:
        'Each game mode will keep its 3 most recent dated backups. The older ones will be permanently deleted at the ' +
        'next backup. They will not go to the Recycle Bin.',
      okLabel: 'Save',
      danger: true,
    })
    expect(save).not.toHaveBeenCalled()
  })

  it('names a single kept backup in the singular, in English and in French', async () => {
    await submitKept(await view(), '1')
    expect(dialog.current?.message).toBe(
      'Each game mode will keep 1 dated backup, the most recent one. The older ones will be permanently deleted at ' +
        'the next backup. They will not go to the Recycle Bin.',
    )
    store.status = { language: 'fr' } as Status
    await submitKept(await view(), '1')
    expect(dialog.current).toMatchObject({
      title: 'Garder moins de backups datés ?',
      message:
        'Chaque mode de jeu gardera 1 backup daté, le plus récent. Les plus anciens seront supprimés définitivement ' +
        'au prochain backup. Ils ne passeront pas par la corbeille.',
      okLabel: 'Enregistrer',
    })
    await submitKept(await view(), '3')
    expect(dialog.current?.message).toBe(
      'Chaque mode de jeu gardera ses 3 backups datés les plus récents. Les plus anciens seront supprimés ' +
        'définitivement au prochain backup. Ils ne passeront pas par la corbeille.',
    )
  })

  it('Cancel leaves the form as typed, not saved', async () => {
    const save = vi.spyOn(api, 'saveBackup')
    const w = await view()
    await folder(w).setValue('/other')
    await submitKept(w, '3')
    dialog.current!.resolve(null)
    await flushPromises()
    expect(save).not.toHaveBeenCalled()
    expect(values(w).slice(1, 3)).toEqual(['/other', '3'])
    expect(mark(w).exists()).toBe(true)
    expect(saveButton(w).attributes('disabled')).toBeUndefined()
    expect(toasts()).toEqual([])
  })

  it.each([
    ['from 0 (all kept) to a number', 0, '50', true],
    ['to a higher number', 10, '11', false],
    ['to 0 (all kept)', 10, '0', false],
    ['to the same number', 10, '10', false],
  ])('%s, from %i to %s: asks first = %s', async (_, before, after, asks) => {
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue(overview({}))
    await submitKept(await view({ keptCopies: before }), after)
    expect(!!dialog.current).toBe(asks)
    expect(save).toHaveBeenCalledTimes(asks ? 0 : 1)
  })

  it('compares with the number saved elsewhere since the form was filled', async () => {
    const save = vi.spyOn(api, 'saveBackup')
    const w = await view()
    await folder(w).setValue('/other')
    config.backup = { ...overview({}), keptCopies: 20 }
    await flushPromises()
    await submitKept(w, '15')
    expect(dialog.current).not.toBeNull()
    expect(save).not.toHaveBeenCalled()
  })
})

describe('line of the git repository', { tags: ['component'] }, () => {
  it('git not found: message in red (error)', async () => {
    const { text, classes } = await gitLine({ gitFound: false })
    expect(text).toBe('git command not found on the machine running the application.')
    expect(classes).toContain('error-text')
  })

  it('error while detecting the repository: message in red', async () => {
    const { text, classes } = await gitLine({ error: 'fatal: dubious ownership' })
    expect(text).toBe('fatal: dubious ownership')
    expect(classes).toContain('error-text')
  })

  it('folder outside a repository, without error: in the colour of the text', async () => {
    const { text, classes } = await gitLine({})
    expect(text).toBe('The saves folder is not in a git repository.')
    expect(classes).toEqual(['git-repo'])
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

describe('git box', { tags: ['component'] }, () => {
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

describe('commit message', { tags: ['component'] }, () => {
  it('takes the default message served by the API (placeholder, button and example)', async () => {
    const english = 'D2R backup of {date} at {time} ({trigger})'
    const w = await view({ git: true, gitMessage: 'my message', defaultGitMessage: english })
    const input = w.get<HTMLInputElement>('.msg-line input')
    expect(input.attributes('placeholder')).toBe(english)
    await w.get('.msg-line button').trigger('click')
    expect(input.element.value).toBe(english)
    expect(w.get('.msg-line button').attributes('disabled')).toBe('')
    await input.setValue('')
    expect(w.get('.msg-line + .field-hint').text()).toContain('Example: D2R backup of 08/12/2026 at 09:05:07 (Manual)')
  })

  it('“Default message” is a framed button (not “ghost”) that puts the default message back', async () => {
    const w = await view({ git: true, gitMessage: 'my message' })
    const button = w.get('.msg-line button')
    expect(button.text()).toBe('Default message')
    expect(button.getComponent(ButtonIcon).props('name')).toBe('defaultText')
    expect(button.classes()).toEqual(['small'])
    expect(button.attributes('disabled')).toBeUndefined()
    const input = w.get<HTMLInputElement>('.msg-line input')
    expect(input.element.value).toBe('my message')
    await button.trigger('click')
    expect(input.element.value).toBe(input.attributes('placeholder'))
    expect(button.attributes('disabled')).toBe('')
  })

  it('follows the default message of the answer of “Save”, then of the state read again', async () => {
    const w = await view({ git: true })
    const placeholder = () => w.get('.msg-line input').attributes('placeholder')
    vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), git: true, defaultGitMessage: 'after the save' })
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(placeholder()).toBe('after the save')
    keepOverview({ ...overview({}), defaultGitMessage: 'read again' })
    await flushPromises()
    expect(placeholder()).toBe('read again')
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

  it('disables the message and its button when git is not checked', async () => {
    const w = await view({ gitMessage: 'my message' })
    expect(w.get('.msg-line input').attributes('disabled')).toBe('')
    expect(w.get('.msg-line button').attributes('disabled')).toBe('')
  })

  it('shows the example of the message at the current date, of the default one when the field is empty', async () => {
    const w = await view({ git: true, gitMessage: 'D2R {trigger} {date}' })
    const example = () => w.get('.msg-line + .field-hint').text().replace(/^.*Example: /, '')
    expect(example()).toBe('D2R Manual 08/12/2026')
    await w.get('.msg-line input').setValue('   ')
    expect(example()).toBe('D2R backup of 08/12/2026 at 09:05:07 (Manual)')
  })
  it('in French, the example keeps the trigger as the backend writes it', async () => {
    store.status = { language: 'fr' } as Status
    const w = await view({ git: true, gitMessage: DEFAULT_MESSAGE_FR, defaultGitMessage: DEFAULT_MESSAGE_FR })
    expect(w.get('.msg-line + .field-hint').text()).toContain('(Manuelle)')
  })
})

describe('SSH key of the push', { tags: ['component'] }, () => {
  it('shows the value received, with its label, its example and its help', async () => {
    const w = await view({ git: true, gitSshKey: 'C:\\keys\\id_ed25519' })
    const field = w.get('.ssh-key')
    expect(field.get('.field-label').text()).toBe('SSH key (push)')
    const input = field.get<HTMLInputElement>('input')
    expect(input.element.value).toBe('C:\\keys\\id_ed25519')
    expect(input.attributes('placeholder')).toBe('C:\\Users\\<you>\\.ssh\\id_ed25519')
    expect(input.attributes('spellcheck')).toBe('false')
    expect(input.element.disabled).toBe(false)
    expect(field.get('.field-hint').text()).toBe(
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

describe('saving of the settings', { tags: ['component'] }, () => {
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
      gitRepo: { ...overview({}).gitRepo, repo: '/saves', branch: 'main' },
    })
    await flushPromises()
    expect(values(w)).toEqual([true, '/mnt/d/copies', '0', false, '0', false, '22', '00', true, 'Copy {date}', ''])
    // the answer replaces the kept configuration
    expect(config.backup).toEqual(expect.objectContaining({ dir: '/mnt/d/copies', gitMessage: 'Copy {date}' }))
    // … and the state shared with the other windows
    expect(backups.overview?.gitRepo.repo).toBe('/saves')
    expect(toasts()).toEqual([['ok', 'Backup settings saved']])
    // nothing left to save
    expect(mark(w).exists()).toBe(false)
    expect(saveButton(w).attributes('disabled')).toBe('')
  })

  it('shows the error of the save and enables the button again', async () => {
    vi.spyOn(api, 'saveBackup').mockRejectedValue(new ApiError(400, 'BAD', 'Choose a backup folder'))
    const w = await view()
    await folder(w).setValue('')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Choose a backup folder']])
    expect(mark(w).exists()).toBe(true)
    expect(saveButton(w).attributes('disabled')).toBeUndefined()
  })
})

describe('mark of the changes not saved', { tags: ['component'] }, () => {
  it('is absent, with Save disabled, until a setting changes, and again once the change is undone', async () => {
    const w = await view()
    expect(mark(w).exists()).toBe(false)
    expect(saveButton(w).attributes('disabled')).toBe('')
    await folder(w).setValue('/other')
    expect(mark(w).text()).toBe('Changes not saved')
    expect(saveButton(w).attributes('disabled')).toBeUndefined()
    await folder(w).setValue('/backups')
    expect(mark(w).exists()).toBe(false)
    expect(saveButton(w).attributes('disabled')).toBe('')
  })

  it('is translated into French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await view()
    await folder(w).setValue('/other')
    expect(mark(w).text()).toBe('Modifications non enregistrées')
  })

  it('ignores the form of a value: a daily time read without its zero is not a change', async () => {
    expect(mark(await view({ dailyTime: '7:05' })).exists()).toBe(false)
  })

  it('waits for the settings: nothing can be saved before they are read', async () => {
    const w = mount(BackupSettings)
    await folder(w).setValue('/early')
    expect(mark(w).exists()).toBe(false)
    expect(saveButton(w).attributes('disabled')).toBe('')
  })

  it('does not appear when only the commit message follows the language', async () => {
    const w = await view({ git: true, gitMessage: 'old one' })
    await folder(w).setValue('/other')
    config.backup = { ...overview({}), git: true, gitMessage: 'new one' }
    await flushPromises()
    await folder(w).setValue('/backups')
    expect(mark(w).exists()).toBe(false)
  })
})

describe('settings changed elsewhere', { tags: ['component'] }, () => {
  it('a form without change follows the whole configuration read again', async () => {
    const w = await view()
    config.backup = { ...overview({}), dir: '/others', keptCopies: 4 }
    await flushPromises()
    expect(values(w).slice(1, 3)).toEqual(['/others', '4'])
    expect(mark(w).exists()).toBe(false)
  })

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
    expect(mark(w).exists()).toBe(false)
    // read again by the kept configuration, because of the refusal: the only case where this window causes it
    vi.mocked(api.settings).mockClear()
    vi.mocked(api.backup).mockClear()
  })
})
