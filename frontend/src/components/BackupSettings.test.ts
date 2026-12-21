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
import BackupSettings from './BackupSettings.vue'

/** message de commit par défaut servi par le backend, dans la langue de l'interface (anglais dans ces tests) */
const DEFAULT_MESSAGE = 'D2R backup of {date} at {time} ({trigger})'
/** le même en français */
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
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  runs = vi.spyOn(api, 'backupRuns').mockResolvedValue(pageOf([]))
  config.backup = null
  config.version = undefined
  vi.spyOn(api, 'settings')
})

afterEach(() => {
  vi.useRealTimers()
  // les réglages viennent de la configuration gardée : le sous-onglet ne relit jamais ceux de l'application
  expect(api.settings).not.toHaveBeenCalled()
})

/** sous-onglet monté : réglages gardés et état servi par l'API, les deux tirés de `o` */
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
/** valeurs du formulaire dans l'ordre de la page : cochée pour une case, valeur sinon */
const values = (w: W) =>
  w
    .findAll<HTMLInputElement | HTMLSelectElement>('form input, form select')
    .map((e) =>
      e.element instanceof HTMLInputElement && e.element.type === 'checkbox' ? e.element.checked : e.element.value,
    )
const rows = (w: W) =>
  w.findAll('li.run').map((li) => [
    li.get('.when-col').text(),
    li.get('.trig').text(),
    li.get('.target').text(),
    li.get('.result').text().replace(/\s+/g, ' '),
    li.get('.dur').text(),
  ])

async function gitLine(gitRepo: Partial<GitRepo>) {
  const w = await view({ gitRepo: overview(gitRepo).gitRepo })
  const line = w.get('.git-repo')
  return { text: line.text(), classes: line.classes() }
}

describe('onglet Sauvegardes', () => {
  it('montre le titre, les réglages reçus et les prochaines copies, en anglais', async () => {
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
    // activée, dossier, copies conservées, démarrage, intervalle, quotidienne, heure, minute, git, message, clé
    expect(values(w)).toEqual([true, '/backups', '10', true, '30', true, '22', '00', false, DEFAULT_MESSAGE, ''])
    expect(w.get('.field small').text()).toBe(
      'Absolute path, outside the saves folder. Each backup goes into /backups/20261208-ROTW.',
    )
    expect(w.findAll('fieldset').map((f) => f.attributes('disabled'))).toEqual([undefined, undefined])
    expect(w.find('.time').classes()).not.toContain('off')
    expect(runButton(w).text()).toBe('Back up now')
    expect(runButton(w).attributes('disabled')).toBeUndefined()
    expect(saveButton(w).text()).toBe('Save')
    expect(w.get('.list-title').text()).toBe('History')
    expect(w.get('.list-empty').text()).toBe('No backup yet.')
    expect(w.find('.pager').exists()).toBe(false)
  })

  it("n'annonce qu'une des deux prochaines copies, ou aucune", async () => {
    expect(stateLines(await view({ nextDailyAt: NEXT_DAILY }))).toEqual(['Next daily backup: 12/08/2026, 10:00 PM'])
    expect(stateLines(await view())).toEqual([])
  })

  it('annonce une copie en cours et grise « Copier maintenant »', async () => {
    const w = await view({ running: true, nextDailyAt: NEXT_DAILY })
    expect(stateLines(w)).toEqual(['Backup in progress…'])
    expect(runButton(w).attributes('disabled')).toBe('')
  })

  it('annonce la copie automatique désactivée, faute de case cochée ou de dossier', async () => {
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

  it("n'affiche rien et grise « Copier maintenant » tant que l'état n'est pas chargé", async () => {
    vi.spyOn(api, 'backup').mockReturnValue(new Promise(() => {}))
    const w = mount(BackupSettings)
    await flushPromises()
    expect(stateLines(w)).toEqual([])
    expect(w.get('.git-repo').text()).toBe('')
    expect(w.get('.git-repo').classes()).toContain('faint')
    expect(runButton(w).attributes('disabled')).toBe('')
  })

  it("montre l'exemple du dossier du jour avec le séparateur du chemin saisi", async () => {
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
  ] as const)("l'exemple montre le dossier du mode affiché (%o) : %s", async (gameMode, folder) => {
    store.status = { language: 'en', gameMode } as Status
    expect((await view()).get('.field code').text()).toBe(`/backups/${folder}`)
  })

  it('l\'exemple suit un changement du mode affiché', async () => {
    const w = await view()
    store.status = { language: 'en', gameMode: { gameKind: 'expansion', hardcore: true } } as Status
    await flushPromises()
    expect(w.get('.field code').text()).toBe('/backups/20261208-EXPANSION-HC')
  })

  it('affiche la copie quotidienne désactivée avec ses listes grisées sur 22:00', async () => {
    const w = await view({ dailyTime: '' })
    expect(values(w).slice(5, 6)).toEqual([false])
    expect(values(w).slice(6, 8)).toEqual(['22', '00'])
    expect(w.get('.time').classes()).toContain('off')
    expect(w.findAll('.time select').map((s) => s.attributes('disabled'))).toEqual(['', ''])
    expect(w.findAll('.time select').map((s) => s.attributes('aria-label'))).toEqual(['Hour', 'Minute'])
  })

  it("complète une heure quotidienne lue sans zéro (7:05) et l'envoie après changement", async () => {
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

  it('est traduit en français', async () => {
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

  it("affiche l'erreur de lecture de l'état ; formulaire par défaut sans configuration lue", async () => {
    vi.spyOn(api, 'backup').mockRejectedValue(new ApiError(500, 'IO', 'Base indisponible'))
    const w = mount(BackupSettings)
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Base indisponible']])
    expect(values(w)).toEqual([false, '', '10', true, '30', true, '22', '00', false, '', ''])
    // configuration lue ensuite (reprise de contact) : le formulaire se remplit
    config.backup = overview({})
    await flushPromises()
    expect(values(w)).toEqual([true, '/backups', '10', true, '30', true, '22', '00', false, DEFAULT_MESSAGE, ''])
  })

  it("remplit le formulaire depuis la configuration gardée, pas depuis l'état relu au montage", async () => {
    config.backup = { ...overview({}), dir: '/gardé' }
    const backup = vi.spyOn(api, 'backup').mockResolvedValue({ ...overview({}), dir: '/relu' })
    const w = mount(BackupSettings)
    await flushPromises()
    // un seul appel, pour l'état (dernière copie, dépôt git, prochaines copies)
    expect(backup).toHaveBeenCalledOnce()
    expect(values(w)[1]).toBe('/gardé')
  })
})

describe('copies conservées', () => {
  const kept = (w: W) => w.get<HTMLInputElement>('.kept input')

  it('un champ entier, au moins 0, avec son aide visible : décompte par mode de jeu, suppression, 0', async () => {
    const w = await view({ keptCopies: 7 })
    expect(w.get('.kept .label').text()).toBe('Dated backups kept per game mode')
    expect(kept(w).element.value).toBe('7')
    expect(kept(w).attributes()).toMatchObject({ type: 'number', min: '0', step: '1' })
    expect(w.get('.kept small').text()).toBe(
      'Counted per game mode: each game mode keeps its most recent dated backups, up to this number. After each ' +
        'backup, the older ones are permanently deleted (not sent to the Recycle Bin). 0 = keep all backups.',
    )
  })

  it('est traduit en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = await view()
    expect(w.get('.kept .label').text()).toBe('Backups datés gardés par mode de jeu')
    expect(w.get('.kept small').text()).toBe(
      'Décompte par mode de jeu : chaque mode de jeu garde ses backups datés les plus récents, jusqu’à ce ' +
        'nombre. Après chaque backup, les plus anciens sont supprimés définitivement (sans passer par la ' +
        'corbeille). 0 = garder tous les backups.',
    )
  })

  it('reste réglable quand la copie automatique est désactivée (la copie immédiate en supprime aussi)', async () => {
    const w = await view({ enabled: false })
    expect(kept(w).attributes('disabled')).toBeUndefined()
  })

  it('Enregistrer envoie le nombre saisi', async () => {
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), keptCopies: 3 })
    const w = await view()
    await kept(w).setValue('3')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ keptCopies: 3 }))
    expect(kept(w).element.value).toBe('3')
  })
})

describe('ligne du dépôt git', () => {
  it('git introuvable : message en rouge (erreur)', async () => {
    const { text, classes } = await gitLine({ gitFound: false })
    expect(text).toBe('git command not found on the machine running the application.')
    expect(classes).toContain('error-text')
    expect(classes).not.toContain('faint')
  })

  it('erreur de détection du dépôt : message en rouge', async () => {
    const { text, classes } = await gitLine({ error: 'fatal: dubious ownership' })
    expect(text).toBe('fatal: dubious ownership')
    expect(classes).toContain('error-text')
    expect(classes).not.toContain('faint')
  })

  it('dossier hors dépôt, sans erreur : information en gris', async () => {
    const { text, classes } = await gitLine({})
    expect(text).toBe('The saves folder is not in a git repository.')
    expect(classes).toContain('faint')
    expect(classes).not.toContain('error-text')
  })

  it('dépôt utilisable : en vert, avec la branche et la branche distante', async () => {
    const { text, classes } = await gitLine({ repo: '/saves', branch: 'main', upstream: 'origin/main' })
    expect(text).toBe('Git repository: /saves, branch main · push to origin/main')
    expect(classes).toContain('ok')
    expect(classes).not.toContain('error-text')
  })

  it('dépôt sans branche (HEAD détachée) ni branche distante : commit seulement', async () => {
    const { text } = await gitLine({ repo: '/saves' })
    expect(text).toBe('Git repository: /saves, branch detached HEAD · no remote branch: commit only')
  })
})

describe('case git', () => {
  const gitBox = (w: W) => w.get<HTMLInputElement>('fieldset:nth-of-type(2) input[type="checkbox"]')

  it('est grisée sans dépôt tant que git est décoché', async () => {
    expect(gitBox(await view()).element.disabled).toBe(true)
  })

  it('reste décochable sans dépôt si git était coché', async () => {
    expect(gitBox(await view({ git: true })).element.disabled).toBe(false)
  })

  it('est utilisable quand le dossier est dans un dépôt', async () => {
    const w = await view({ gitRepo: overview({ repo: '/saves' }).gitRepo })
    expect(gitBox(w).element.disabled).toBe(false)
    await gitBox(w).setValue(true)
    expect(w.get<HTMLInputElement>('.msg-line input').element.disabled).toBe(false)
  })
})

describe('message de commit', () => {
  it("prend le message par défaut servi par l'API (placeholder, bouton et exemple)", async () => {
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

  it('« Default message » est un bouton encadré (pas « ghost ») qui remet le message par défaut', async () => {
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

  it('suit le message par défaut des réponses de « Save » et de « Back up now »', async () => {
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

  it('le champ non modifié suit le message de la configuration relue (autre langue enregistrée), seul', async () => {
    const w = await view({ git: true, gitMessage: 'ancien' })
    await w.get('input[type="text"]').setValue('/en/cours')
    config.backup = { ...overview({}), git: true, gitMessage: 'nouveau', dir: '/autre' }
    await flushPromises()
    expect(w.get<HTMLInputElement>('.msg-line input').element.value).toBe('nouveau')
    expect(values(w)[1]).toBe('/en/cours')
  })

  it("une saisie en cours n'est jamais écrasée par le message de la configuration relue", async () => {
    const w = await view({ git: true, gitMessage: 'ancien' })
    const input = w.get<HTMLInputElement>('.msg-line input')
    await input.setValue('mon message')
    config.backup = { ...overview({}), git: true, gitMessage: 'nouveau' }
    await flushPromises()
    expect(input.element.value).toBe('mon message')
  })

  it('ni le rafraîchissement ni « Back up now » ne changent le message du champ', async () => {
    const w = await view({ git: true, gitMessage: 'ancien' })
    vi.spyOn(api, 'backup').mockResolvedValue({ ...overview({}), git: true, gitMessage: 'relu' })
    vi.advanceTimersByTime(5000)
    await flushPromises()
    vi.spyOn(api, 'runBackup').mockResolvedValue({ ...overview({}), gitMessage: 'copie', lastRun: run(1) })
    await runButton(w).trigger('click')
    await flushPromises()
    expect(w.get<HTMLInputElement>('.msg-line input').element.value).toBe('ancien')
  })

  it('grise le message et son bouton quand git est décoché', async () => {
    const w = await view({ gitMessage: 'mon message' })
    expect(w.get('.msg-line input').attributes('disabled')).toBe('')
    expect(w.get('.msg-line button').attributes('disabled')).toBe('')
    expect(w.findAll('.field.off')).toHaveLength(2)
  })

  it("montre l'exemple du message à la date du jour, ou du message par défaut si le champ est vide", async () => {
    const w = await view({ git: true, gitMessage: 'D2R {trigger} {date}' })
    const example = () => w.get('.msg-line + small').text().replace(/^.*Example: /, '')
    expect(example()).toBe('D2R Manual 08/12/2026')
    await w.get('.msg-line input').setValue('   ')
    expect(example()).toBe('D2R backup of 08/12/2026 at 09:05:07 (Manual)')
  })
})

describe('clé SSH du push', () => {
  it('affiche la valeur reçue, avec son libellé, son exemple et son aide', async () => {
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

  it('est désactivé quand git est décoché', async () => {
    const w = await view({ git: false, gitSshKey: '' })
    expect(w.get<HTMLInputElement>('.ssh-key input').element.disabled).toBe(true)
  })

  it('Enregistrer envoie la clé modifiée', async () => {
    const w = await view({ git: true, gitSshKey: '' })
    const save = vi.spyOn(api, 'saveBackup').mockResolvedValue({ ...overview({}), git: true, gitSshKey: '/k/id' })
    await w.get('.ssh-key input').setValue('  /k/id  ')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ git: true, gitSshKey: '/k/id' }))
    expect(w.get<HTMLInputElement>('.ssh-key input').element.value).toBe('/k/id')
  })
})

describe('enregistrement des réglages', () => {
  it('envoie le formulaire, reprend les valeurs du serveur et l’annonce', async () => {
    let resolve!: (o: BackupOverview) => void
    const save = vi.spyOn(api, 'saveBackup').mockReturnValue(new Promise((r) => (resolve = r)))
    const w = await view({ git: true })
    const inputs = w.findAll('form input')
    await inputs[1].setValue('  /mnt/d/copies  ')
    // vide : 0, toutes les copies gardées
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
      // version des réglages gardés : refusé si modifiés ailleurs depuis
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
    // la réponse remplace la configuration gardée
    expect(config.backup).toEqual(expect.objectContaining({ dir: '/mnt/d/copies', gitMessage: 'Copie {date}' }))
    expect(stateLines(w)).toEqual(['Next backup during the game: 12/08/2026, 09:35 AM'])
    expect(toasts()).toEqual([['ok', 'Backup settings saved']])
    expect(saveButton(w).attributes('disabled')).toBeUndefined()
  })

  it("affiche l'erreur d'enregistrement et réactive le bouton", async () => {
    vi.spyOn(api, 'saveBackup').mockRejectedValue(new ApiError(400, 'BAD', 'Choose a backup folder'))
    const w = await view({ dir: '' })
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Choose a backup folder']])
    expect(saveButton(w).attributes('disabled')).toBeUndefined()
  })
})

describe('réglages modifiés ailleurs', () => {
  it('refus : le message est affiché et le formulaire reprend la configuration relue', async () => {
    const message = 'Settings were changed elsewhere since this page read them: they were read again.'
    vi.spyOn(api, 'saveBackup').mockRejectedValue(new ApiError(409, 'SETTINGS_CHANGED', message))
    const w = await view()
    // relus : dossier et message changés ailleurs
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
    // relus par la configuration gardée, à cause du refus : le seul cas où ce sous-onglet les fait relire
    vi.mocked(api.settings).mockClear()
  })
})

describe('copie immédiate', () => {
  it("copie, revient à la première page de l'historique et annonce les fichiers copiés", async () => {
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

  it('nomme tous les dossiers remplis, ou un tiret quand aucun mode n’avait de fichiers', async () => {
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
  ])('accorde le nombre de fichiers copiés en %s', async (language, texts) => {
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

  it("affiche l'erreur de la copie", async () => {
    const last = run(2, { unchangedFiles: 0, error: 'Saves folder not found: /saves' })
    vi.spyOn(api, 'runBackup').mockResolvedValue({ ...overview({}), lastRun: last })
    const w = await view()
    await runButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Saves folder not found: /saves']])
  })

  it('affiche aussi en toast une erreur git', async () => {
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

  it("affiche l'erreur de l'appel et réactive le bouton", async () => {
    vi.spyOn(api, 'runBackup').mockRejectedValue(new ApiError(400, 'BAD', 'No backup folder configured'))
    const w = await view()
    await runButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'No backup folder configured']])
    expect(runButton(w).attributes('disabled')).toBeUndefined()
  })
})

describe('historique des copies', () => {
  it('résume chaque copie : date, déclencheur, dossier, résultat, git et durée', async () => {
    runs.mockResolvedValue(
      pageOf([
        run(9, {
          startedAt: NOW.toISOString(),
          durationMs: 1530,
          triggerType: 'DAILY',
          targetDirs: ['D:\\Backups\\20261208-ROTW', 'D:\\Backups\\20261208-EXPANSION-HC'],
          createdFolder: true,
          copiedFiles: 1234,
          copiedBytes: 1536,
          unchangedFiles: 2,
          copiedNames: 'Azula.d2s\nMules/Toto.d2s',
          gitStatus: 'PUSHED',
          gitCommit: 'abc1234',
        }),
        run(8, { triggerType: 'STARTUP', gitStatus: 'NOTHING' }),
        run(7, {
          triggerType: 'GAME_START',
          copiedFiles: 2,
          copiedBytes: 100,
          unchangedFiles: 3,
          failedFiles: 1,
          copiedNames: 'A.d2s\nB.d2s',
          error: 'C.d2s : locked',
          gitStatus: 'COMMITTED',
          gitCommit: 'def5678',
          gitMessage: 'No upstream branch: not pushed',
        }),
        run(6, { triggerType: 'GAME', unchangedFiles: 4, failedFiles: 1, error: 'D.d2s : locked' }),
        run(5, { triggerType: 'GAME_STOP', unchangedFiles: 0, error: 'Saves folder not found: /saves' }),
        run(4, { gitStatus: 'PUSHED' }),
        run(3, { gitStatus: 'ERROR', gitCommit: 'aaa1111', gitMessage: 'git push : rejected' }),
        run(2, { gitStatus: 'ERROR', gitMessage: 'git add : code 128' }),
      ]),
    )
    const w = await view()
    expect(rows(w)).toEqual([
      [
        '12/08/2026, 09:05 AM',
        'Daily',
        '20261208-ROTW, 20261208-EXPANSION-HC new folder',
        '1,234 files copied · 1.5 KB · 2 up to date git: abc1234 pushed',
        '1.5 s',
      ],
      [
        '12/08/2026, 09:05 AM',
        'Startup',
        '20261208-ROTW',
        'No change (5 files up to date) git: nothing to commit',
        '250 ms',
      ],
      [
        '12/08/2026, 09:05 AM',
        'Game launched',
        '20261208-ROTW',
        '2 files copied · 100 B · 3 up to date · 1 failure git: commit def5678',
        '250 ms',
      ],
      [
        '12/08/2026, 09:05 AM',
        'During the game',
        '20261208-ROTW',
        'No change (4 files up to date) · 1 failure',
        '250 ms',
      ],
      ['12/08/2026, 09:05 AM', 'Game closed', '20261208-ROTW', 'Saves folder not found: /saves', '250 ms'],
      ['12/08/2026, 09:05 AM', 'Manual', '20261208-ROTW', 'No change (5 files up to date) git: pushed', '250 ms'],
      [
        '12/08/2026, 09:05 AM',
        'Manual',
        '20261208-ROTW',
        'No change (5 files up to date) git: commit aaa1111, push failed',
        '250 ms',
      ],
      ['12/08/2026, 09:05 AM', 'Manual', '20261208-ROTW', 'No change (5 files up to date) git: error', '250 ms'],
    ])
    const items = w.findAll('li.run')
    expect(items.map((li) => li.classes())).toEqual([
      ['run'],
      ['run', 'idle'],
      ['run', 'error'],
      ['run', 'error'],
      ['run', 'error'],
      ['run', 'idle'],
      ['run', 'idle'],
      ['run', 'idle'],
    ])
    expect(w.findAll('.trig').map((b) => b.classes()[2])).toEqual([
      'daily',
      'startup',
      'game_start',
      'game',
      'game_stop',
      'manual',
      'manual',
      'manual',
    ])
    expect(items[0].get('.target').attributes('title')).toBe('D:\\Backups\\20261208-ROTW\nD:\\Backups\\20261208-EXPANSION-HC')
    expect(w.findAll('.badge.git').map((b) => [b.classes()[2], b.attributes('title')])).toEqual([
      ['pushed', ''],
      ['nothing', ''],
      ['committed', 'No upstream branch: not pushed'],
      ['pushed', ''],
      ['error', 'git push : rejected'],
      ['error', 'git add : code 128'],
    ])
    expect(w.findAll('.result .error-text[title]').map((e) => e.attributes('title'))).toEqual([
      'C.d2s : locked',
      'D.d2s : locked',
    ])
    expect(w.findAll('details').map((d) => d.classes())).toEqual([
      [],
      ['plain'],
      [],
      ['plain'],
      ['plain'],
      ['plain'],
      [],
      [],
    ])
  })

  it('en français, le déclencheur s’accorde avec « backup » ; l’exemple git garde le texte du backend', async () => {
    store.status = { language: 'fr' } as Status
    runs.mockResolvedValue(pageOf([run(2, { triggerType: 'DAILY' }), run(1, { triggerType: 'MANUAL' })]))
    const w = await view({ git: true, gitMessage: DEFAULT_MESSAGE_FR, defaultGitMessage: DEFAULT_MESSAGE_FR })
    expect(w.findAll('li.run .trig').map((b) => b.text())).toEqual(['Quotidien', 'Manuel'])
    expect(w.get('.msg-line + small').text()).toContain('(Manuelle)')
  })

  it.each([
    ['en', ['1 file copied · 1 B · 0 up to date · 1 failure', '2 files copied · 2 B · 0 up to date · 2 failures']],
    ['fr', ['1 fichier copié · 1 o · 0 à jour · 1 échec', '2 fichiers copiés · 2 o · 0 à jour · 2 échecs']],
  ])('accorde les nombres de fichiers copiés et d’échecs en %s', async (language, texts) => {
    store.status = { language } as Status
    const counted = (n: number) => run(n, { copiedFiles: n, copiedBytes: n, unchangedFiles: 0, failedFiles: n })
    runs.mockResolvedValue(pageOf([counted(1), counted(2)]))
    expect(rows(await view()).map((r) => r[3])).toEqual(texts)
  })

  it.each([
    ['en', ['No change (0 files up to date)', 'No change (1 file up to date)', 'No change (2 files up to date)']],
    [
      'fr',
      [
        'Aucun changement (0 fichier à jour)',
        'Aucun changement (1 fichier à jour)',
        'Aucun changement (2 fichiers à jour)',
      ],
    ],
  ])('accorde le nombre de fichiers à jour d’une copie sans changement en %s', async (language, texts) => {
    store.status = { language } as Status
    runs.mockResolvedValue(pageOf([0, 1, 2].map((n) => run(n + 1, { copiedFiles: 0, unchangedFiles: n }))))
    expect(rows(await view()).map((r) => r[3])).toEqual(texts)
  })

  it('une copie sans dossier rempli (aucun mode n’avait de fichiers) : un tiret, sans titre', async () => {
    runs.mockResolvedValue(pageOf([run(1, { unchangedFiles: 0, targetDirs: [] })]))
    const target = (await view()).get('li.run .target')
    expect(target.text()).toBe('—')
    expect(target.attributes('title')).toBeUndefined()
  })

  it('détaille une copie dépliable : fichiers copiés, erreur et message git', async () => {
    runs.mockResolvedValue(
      pageOf([
        run(3, {
          targetDirs: ['/backups/20261208-ROTW', '/backups/20261208-EXPANSION'],
          copiedFiles: 2,
          copiedNames: 'A.d2s\nB.d2s',
          error: 'C.d2s : locked',
          failedFiles: 1,
          gitStatus: 'COMMITTED',
          gitCommit: 'def5678',
          gitMessage: 'No upstream branch: not pushed',
        }),
        run(2, { gitStatus: 'ERROR', gitMessage: 'git add : code 128' }),
      ]),
    )
    const [first, second] = (await view()).findAll('li.run')
    expect(first.get('.files-title').text().replace(/\s+/g, ' ')).toBe('Copied files —')
    expect(first.findAll('.files .dirs li code').map((c) => c.text())).toEqual([
      '/backups/20261208-ROTW',
      '/backups/20261208-EXPANSION',
    ])
    expect(first.findAll('.files .names li code').map((c) => c.text())).toEqual(['A.d2s', 'B.d2s'])
    expect(first.get('.files > .error-text').text()).toBe('C.d2s : locked')
    expect(first.get('.git-msg').text()).toBe('No upstream branch: not pushed')
    expect(first.get('.git-msg').classes()).toContain('faint')
    expect(second.find('.files-title').exists()).toBe(false)
    expect(second.find('.files ul').exists()).toBe(false)
    expect(second.find('.files > .error-text:not(.git-msg)').exists()).toBe(false)
    expect(second.get('.git-msg').text()).toBe('git add : code 128')
    expect(second.get('.git-msg').classes()).toContain('error-text')
  })
})

describe("pagination de l'historique", () => {
  it('reprend la taille de page mémorisée, ou 20 si elle est illisible', async () => {
    localStorage.setItem('d2r.backupPageSize', '50')
    await view()
    expect(runs).toHaveBeenLastCalledWith(0, 50)
    localStorage.setItem('d2r.backupPageSize', 'abc')
    await view()
    expect(runs).toHaveBeenLastCalledWith(0, 20)
  })

  it('change de page', async () => {
    runs.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    expect(w.get('.pager').text()).toContain('1–20 of 45')
    runs.mockResolvedValue(pageOf([run(2)], 45, 1))
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    expect(runs).toHaveBeenLastCalledWith(1, 20)
    expect(w.get('.pager').text()).toContain('21–40 of 45')
  })

  it('change la taille de page en gardant la première ligne affichée, et la mémorise', async () => {
    runs.mockResolvedValue(pageOf([run(1)], 245))
    const w = await view()
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(runs).toHaveBeenLastCalledWith(12, 20)
    await w.get('.pager select').setValue('50')
    await flushPromises()
    expect(runs).toHaveBeenLastCalledWith(4, 50)
    expect(localStorage.getItem('d2r.backupPageSize')).toBe('50')
  })

  it('revient à la dernière page quand la page demandée est au-delà de la fin', async () => {
    runs.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    // des copies ont été effacées entre-temps : il n'en reste que 25, la page 3 n'existe plus
    runs.mockResolvedValueOnce(pageOf([], 25, 2)).mockResolvedValueOnce(pageOf([run(9)], 25, 1))
    await w.get('.pager button[title="Last page"]').trigger('click')
    await flushPromises()
    expect(runs.mock.calls.slice(1)).toEqual([
      [2, 20],
      [1, 20],
    ])
    expect(w.get('.pager').text()).toContain('21–25 of 25')
  })

  it("n'insiste pas sur la première page vide, même si le total dit le contraire", async () => {
    runs.mockResolvedValue(pageOf([], 3))
    const w = await view()
    expect(runs).toHaveBeenCalledTimes(1)
    expect(w.get('.list-empty').text()).toBe('No backup yet.')
  })

  it("affiche l'erreur d'un changement de page ou de taille", async () => {
    runs.mockResolvedValue(pageOf([run(1)], 45))
    const w = await view()
    runs.mockRejectedValue(new Error('Base indisponible'))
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

describe('rafraîchissement', () => {
  it("relit l'état et l'historique toutes les 5 s sans toucher au formulaire, et s'arrête au démontage", async () => {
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

  it("s'arrête quand l'onglet est caché et reprend aussitôt quand il revient", async () => {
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
