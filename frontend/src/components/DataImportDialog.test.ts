import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type DataImportInspection,
  type DataImportResult,
  type ImportedCollection,
  type ImportedDatedCollection,
  type Settings,
  type Status,
  type BackupOverview,
} from '../api'
import { config } from '../config'
import { formatDate } from '../i18n'
import { store } from '../store'
import DataImportDialog from './DataImportDialog.vue'

const EXPORTED = Date.UTC(2026, 11, 20, 14, 5)
const STARTED = Date.UTC(2026, 10, 2, 9, 30)
const CURRENT_START = Date.UTC(2026, 11, 1, 18, 0)
const ZIP = new File([new Uint8Array([80, 75, 3, 4])], 'export.zip', { type: 'application/zip' })

const ROTW = { gameKind: 'rotw', hardcore: false } as const
const EXP_HC = { gameKind: 'expansion', hardcore: true } as const

/** collection importée de `found` trouvailles, la collection actuelle du mode étant commencée avec `current` */
const started = (found: number, current: number): ImportedCollection => ({
  mode: ROTW,
  startedAt: STARTED,
  found,
  current: { state: 'started', startedAt: CURRENT_START, found: current },
})

function inspection(over: Partial<DataImportInspection> = {}): DataImportInspection {
  return {
    exportedAt: EXPORTED,
    applicationVersion: '1.4.0',
    settings: true,
    collections: [],
    favouriteLists: [],
    histories: [],
    datedCollections: [],
    trophies: [],
    ...over,
  }
}

function open(i: DataImportInspection = inspection()) {
  return mount(DataImportDialog, { props: { file: ZIP, inspection: i }, attachTo: document.body })
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  config.settings = { language: 'en', datedCollections: true } as Settings
  // relectures qui suivent un import qui a écrit
  vi.spyOn(api, 'settings').mockResolvedValue({ language: 'en', settingsVersion: 1 } as Settings)
  vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion: 1 } as BackupOverview)
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
})

describe('contenu du fichier', () => {
  it('donne la date et la version de l’export, puis les deux règles de l’import', () => {
    const w = open()
    expect(w.get('[role="dialog"] h3').text()).toBe('Import data')
    expect(w.get('.origin').text()).toBe(`Export of ${formatDate(EXPORTED)}, made by D2R Save Manager 1.4.0.`)
    expect(w.get('.rules').text()).toBe(
      'The files listed replace those of the application, without a copy of what they replace. ' +
        'What the file does not hold is kept.',
    )
  })

  it('dit si les réglages sont remplacés, chemins compris, ou gardés', async () => {
    const w = open()
    expect(w.get('.settings').text()).toBe(
      'Settings: replace the current settings; the paths of another computer are imported as they are',
    )
    await w.setProps({ inspection: inspection({ settings: false }) })
    expect(w.get('.settings').text()).toBe('Settings: not in the file, the current settings are kept')
  })

  it('compare chaque collection à celle du mode, commencée, pas commencée ou illisible', () => {
    const w = open(
      inspection({
        collections: [
          started(52, 40),
          {
            mode: EXP_HC,
            startedAt: STARTED,
            found: 3,
            current: { state: 'notStarted', startedAt: null, found: null },
          },
          {
            mode: { gameKind: 'rotw', hardcore: true },
            startedAt: STARTED,
            found: 3,
            current: { state: 'unreadable', startedAt: null, found: null },
          },
        ],
      }),
    )
    expect(w.get('.collections h4').text()).toBe('Collections')
    const rows = w.findAll('.collections li')
    expect(rows.map((r) => [r.get('.mode').text(), r.get('.imported').text(), r.get('.current').text()])).toEqual([
      [
        'Reign of the Warlock, Softcore',
        `imported: started on ${formatDate(STARTED)}, 52 found`,
        `current: started on ${formatDate(CURRENT_START)}, 40 found`,
      ],
      ['Expansion, Hardcore', `imported: started on ${formatDate(STARTED)}, 3 found`, 'current: not started'],
      [
        'Reign of the Warlock, Hardcore',
        `imported: started on ${formatDate(STARTED)}, 3 found`,
        'current: cannot be read',
      ],
    ])
    expect(w.find('.fewer').exists()).toBe(false)
  })

  it('avertit quand une collection importée a moins de trouvailles que l’actuelle', () => {
    const w = open(inspection({ collections: [started(12, 40)] }))
    expect(w.get('.collections li .fewer').text()).toBe(
      'Warning: the imported collection holds fewer finds (12) than the current one (40).',
    )
  })

  it('marque chaque liste de favoris et chaque historique remplacés ou nouveaux', () => {
    const w = open(
      inspection({
        favouriteLists: [
          { mode: ROTW, name: 'Runes', exists: true },
          { mode: EXP_HC, name: 'Build', exists: false },
        ],
        histories: [
          { history: 'scans', exists: true },
          { history: 'backups', exists: false },
        ],
      }),
    )
    expect(w.get('.lists h4').text()).toBe('Favourite lists')
    expect(w.findAll('.lists li').map((r) => [r.get('.mode').text(), r.get('.name').text(), r.get('.fate').text()]))
      .toEqual([
        ['Reign of the Warlock, Softcore', 'Runes', 'replaces the existing list'],
        ['Expansion, Hardcore', 'Build', 'new'],
      ])
    expect(w.get('.histories h4').text()).toBe('Histories')
    expect(w.findAll('.histories li').map((r) => [r.get('.name').text(), r.get('.fate').text()])).toEqual([
      ['Scan history', 'replaces the current history'],
      ['Backup history', 'new'],
    ])
  })

  it('sans collection, liste ni historique, ne montre pas leurs parties', () => {
    const w = open()
    expect(w.find('.collections').exists()).toBe(false)
    expect(w.find('.lists').exists()).toBe(false)
    expect(w.find('.histories').exists()).toBe(false)
  })
})

describe('fermeture sans import', () => {
  it('prend le focus sur Annuler ; Annuler, Échap et un clic dehors ferment sans rien envoyer', async () => {
    const send = vi.spyOn(api, 'importData')
    const w = open()
    const cancel = w.get<HTMLButtonElement>('.actions .cancel')
    expect(cancel.text()).toBe('Cancel')
    expect(document.activeElement).toBe(cancel.element)
    await cancel.trigger('click')
    await w.get('.dialog').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(1)
    await w.get('.dialog').trigger('keydown', { key: 'Escape' })
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(3)
    expect(send).not.toHaveBeenCalled()
  })

  it('s’ouvre en haut : Annuler prend le focus sans défiler ; les boutons restent sous le contenu', () => {
    const focus = vi.spyOn(HTMLElement.prototype, 'focus')
    const w = open()
    expect(focus).toHaveBeenCalledOnce()
    expect(focus.mock.contexts[0]).toBe(w.get('.actions .cancel').element)
    expect(focus).toHaveBeenCalledWith({ preventScroll: true })
    // le contenu défile seul ; le pied (boutons, avancement, refus) est hors de lui
    const body = w.get('.dialog > .body')
    expect(body.find('h3').exists()).toBe(true)
    expect(body.find('.origin').exists()).toBe(true)
    expect(body.find('.rules').exists()).toBe(true)
    expect(body.find('.actions').exists()).toBe(false)
    expect(w.find('.dialog > .footer > .actions').exists()).toBe(true)
  })

  it('Échap ne remonte pas à la fenêtre qui la contient', async () => {
    const outer = vi.fn()
    const w = open()
    w.element.parentElement!.addEventListener('keydown', outer)
    await w.get('.dialog').trigger('keydown', { key: 'Escape' })
    expect(outer).not.toHaveBeenCalled()
  })
})

const DATED_START = Date.UTC(2026, 11, 5, 20, 0)
const OTHER_START = Date.UTC(2026, 10, 20, 8, 0)

/** collection datée d'un mode apportée par le zip, commencée à `DATED_START`, sans collection datée en cours */
const dated = (over: Partial<ImportedDatedCollection> = {}): ImportedDatedCollection => ({
  mode: ROTW,
  startedAt: DATED_START,
  currentStartedAt: null,
  currentUnreadable: false,
  alreadyTrophy: false,
  currentWonAsTrophy: false,
  choiceRequired: false,
  ...over,
})

describe('collections datées du fichier', () => {
  it('dit, par mode, la collection datée du fichier et ce qu’elle devient', () => {
    const w = open(
      inspection({
        datedCollections: [
          dated(),
          dated({ mode: EXP_HC, currentStartedAt: OTHER_START, choiceRequired: true }),
          dated({ mode: { gameKind: 'rotw', hardcore: true }, currentUnreadable: true, choiceRequired: true }),
          dated({ mode: { gameKind: 'expansion', hardcore: false }, alreadyTrophy: true }),
        ],
      }),
    )
    expect(w.get('.dated h4').text()).toBe('Dated collections')
    const rows = w.findAll('.dated li')
    expect(rows.map((r) => [r.get('.mode').text(), r.get('.imported').text(), r.get('.fate').text()])).toEqual([
      ['Reign of the Warlock, Softcore', `imported: started on ${formatDate(DATED_START)}`, 'put back'],
      [
        'Expansion, Hardcore',
        `imported: started on ${formatDate(DATED_START)}`,
        `another one is in progress, started on ${formatDate(OTHER_START)}: your choice below`,
      ],
      [
        'Reign of the Warlock, Hardcore',
        `imported: started on ${formatDate(DATED_START)}`,
        'another one is in progress and cannot be read: your choice below',
      ],
      [
        'Expansion, Softcore',
        `imported: started on ${formatDate(DATED_START)}`,
        'not put back: a trophy has its start date',
      ],
    ])
    expect(w.find('.dated .won').exists()).toBe(false)
  })

  it('dit la collection datée en cours de même date de début remplacée', () => {
    const w = open(inspection({ datedCollections: [dated({ currentStartedAt: DATED_START })] }))
    expect(w.get('.dated li .fate').text()).toBe('replaces the one in progress, which has the same start date')
  })

  it('avertit que la collection datée en cours prend fin, même quand le fichier n’apporte que des trophées', () => {
    const w = open(
      inspection({
        datedCollections: [
          dated({ currentStartedAt: OTHER_START, currentWonAsTrophy: true }),
          dated({ mode: EXP_HC, startedAt: null, currentStartedAt: OTHER_START, currentWonAsTrophy: true }),
        ],
      }),
    )
    const [both, trophiesOnly] = w.findAll('.dated li')
    const won = 'The dated collection in progress ends: a trophy of the zip has its start date. It is set aside.'
    expect(both.get('.fate').text()).toBe('put back')
    expect(both.get('.won').text()).toBe(won)
    expect(trophiesOnly.get('.mode').text()).toBe('Expansion, Hardcore')
    expect(trophiesOnly.find('.imported').exists()).toBe(false)
    expect(trophiesOnly.find('.fate').exists()).toBe(false)
    expect(trophiesOnly.get('.won').text()).toBe(won)
  })

  it('sans collection datée dans le fichier, n’en dit rien', () => {
    expect(open().find('.dated').exists()).toBe(false)
  })

  it.each([
    ['réglage coupé', () => (config.settings = { language: 'en', datedCollections: false } as Settings)],
    ['réglages pas encore lus', () => (config.settings = null)],
  ])('%s : ne dit rien des collections datées', (_name, set) => {
    set()
    expect(open(inspection({ datedCollections: [dated()] })).find('.dated').exists()).toBe(false)
  })
})

describe('trophées du fichier', () => {
  /** lignes de la partie des trophées : mode, nombre du fichier, nouveaux */
  const rows = (w: ReturnType<typeof open>) =>
    w.findAll('.trophies li').map((r) => [r.get('.mode').text(), r.get('.count').text(), r.get('.fate').text()])

  it('dit, par mode, les trophées du fichier et combien sont nouveaux, même sans collection datée du mode', () => {
    const w = open(
      inspection({
        datedCollections: [dated()],
        trophies: [
          { mode: ROTW, trophies: 3, trophiesAdded: 2 },
          { mode: EXP_HC, trophies: 1, trophiesAdded: 1 },
          { mode: { gameKind: 'rotw', hardcore: true }, trophies: 2, trophiesAdded: 0 },
        ],
      }),
    )
    expect(w.get('.trophies h4').text()).toBe('Trophies')
    expect(rows(w)).toEqual([
      ['Reign of the Warlock, Softcore', '3 trophies in the file', '2 new'],
      ['Expansion, Hardcore', '1 trophy in the file', '1 new'],
      ['Reign of the Warlock, Hardcore', '2 trophies in the file', 'already there'],
    ])
  })

  it('en français, au singulier et au pluriel', async () => {
    store.status = { language: 'fr' } as Status
    const w = open(
      inspection({
        trophies: [
          { mode: ROTW, trophies: 3, trophiesAdded: 2 },
          { mode: EXP_HC, trophies: 1, trophiesAdded: 1 },
          { mode: { gameKind: 'rotw', hardcore: true }, trophies: 2, trophiesAdded: 0 },
        ],
      }),
    )
    expect(w.get('.trophies h4').text()).toBe('Trophées')
    expect(rows(w).map(([, count, fate]) => [count, fate])).toEqual([
      ['3 trophées dans le fichier', '2 nouveaux'],
      ['1 trophée dans le fichier', '1 nouveau'],
      ['2 trophées dans le fichier', 'déjà là'],
    ])
  })

  it('ne montre pas un mode sans trophée dans le fichier, ni la partie quand aucun n’en a', () => {
    const w = open(
      inspection({
        trophies: [
          { mode: ROTW, trophies: 0, trophiesAdded: 0 },
          { mode: EXP_HC, trophies: 1, trophiesAdded: 0 },
        ],
      }),
    )
    expect(rows(w)).toEqual([['Expansion, Hardcore', '1 trophy in the file', 'already there']])
    expect(open(inspection({ trophies: [{ mode: ROTW, trophies: 0, trophiesAdded: 0 }] })).find('.trophies').exists())
      .toBe(false)
    expect(open().find('.trophies').exists()).toBe(false)
  })

  it.each([
    ['réglage coupé', () => (config.settings = { language: 'en', datedCollections: false } as Settings)],
    ['réglages pas encore lus', () => (config.settings = null)],
  ])('%s : ne dit rien des trophées', (_name, set) => {
    set()
    const w = open(inspection({ trophies: [{ mode: ROTW, trophies: 3, trophiesAdded: 2 }] }))
    expect(w.find('.trophies').exists()).toBe(false)
  })
})

describe('choix entre les collections datées du fichier et celles en cours', () => {
  const RESULT: DataImportResult = {
    settings: false,
    collections: 1,
    favouriteLists: 0,
    histories: 0,
    datedCollections: [],
    trophies: [],
  }
  const CONFLICT = inspection({
    datedCollections: [dated({ currentStartedAt: OTHER_START, choiceRequired: true }), dated({ mode: EXP_HC })],
  })

  it('un choix pour tout le fichier, demandé avant l’import : la réponse part avec lui', async () => {
    const run = vi.spyOn(api, 'importData').mockResolvedValue(RESULT)
    const w = open(CONFLICT)
    const choice = w.get('.dated-choice')
    expect(choice.get('.question').text()).toBe(
      'The zip holds other dated collections than those in progress. Which ones do you keep?',
    )
    expect(choice.findAll('label').map((l) => l.text())).toEqual([
      'Keep those in progress',
      'Take those of the zip. Those in progress are set aside.',
    ])
    const ok = w.get<HTMLButtonElement>('.actions .danger')
    expect(ok.element.disabled).toBe(true)
    await choice.get('input[value="replace"]').setValue()
    expect(ok.element.disabled).toBe(false)
    await ok.trigger('click')
    await flushPromises()
    expect(run).toHaveBeenCalledWith(ZIP, 'replace')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('réglage coupé : le choix reste demandé, sans le reste des collections datées', () => {
    config.settings = { language: 'en', datedCollections: false } as Settings
    const w = open(CONFLICT)
    expect(w.find('.dated').exists()).toBe(false)
    expect(w.find('.dated-choice').exists()).toBe(true)
    expect(w.get<HTMLButtonElement>('.actions .danger').element.disabled).toBe(true)
  })

  it('le backend demande le choix (état changé) : la question vient, puis le choix part', async () => {
    const run = vi
      .spyOn(api, 'importData')
      .mockRejectedValueOnce(new ApiError(409, 'DATED_COLLECTION_CHOICE_REQUIRED', 'Choose. Nothing was written.'))
      .mockResolvedValueOnce(RESULT)
    const w = open(inspection({ datedCollections: [dated()] }))
    const ok = w.get<HTMLButtonElement>('.actions .danger')
    await ok.trigger('click')
    await flushPromises()
    expect(run).toHaveBeenCalledWith(ZIP, undefined)
    expect(w.find('.import-error').exists()).toBe(false)
    expect(w.find('.dated-choice').exists()).toBe(true)
    expect(ok.element.disabled).toBe(true)
    await w.get('.dated-choice input[value="keep"]').setValue()
    await ok.trigger('click')
    await flushPromises()
    expect(run).toHaveBeenLastCalledWith(ZIP, 'keep')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('la question demandée par le backend prend le focus', async () => {
    vi.spyOn(api, 'importData').mockRejectedValue(new ApiError(409, 'DATED_COLLECTION_CHOICE_REQUIRED', 'Choose.'))
    const w = open(inspection({ datedCollections: [dated()] }))
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    expect(document.activeElement).toBe(w.get('.dated-choice input[value="keep"]').element)
    // la question vient dans le contenu qui défile, et s'y montre en prenant le focus
    expect(w.find('.body .dated-choice').exists()).toBe(true)
  })

  it('choix envoyé, mais encore refusé : le message du backend', async () => {
    vi.spyOn(api, 'importData').mockRejectedValue(new ApiError(409, 'DATED_COLLECTION_CHOICE_REQUIRED', 'Choose.'))
    const w = open(CONFLICT)
    await w.get('.dated-choice input[value="keep"]').setValue()
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    expect(w.get('.import-error.error-text').text()).toBe('Choose.')
  })

  it('aucun choix demandé quand aucune collection datée en cours n’est en conflit', () => {
    const w = open(inspection({ datedCollections: [dated()] }))
    expect(w.find('.dated-choice').exists()).toBe(false)
    expect(w.get<HTMLButtonElement>('.actions .danger').element.disabled).toBe(false)
  })
})

describe('ce que dit l’import des collections datées', () => {
  const DONE = 'Data imported: settings kept; collections: 1; favourite lists: 0; histories: 0.'
  const result = (
    datedCollections: DataImportResult['datedCollections'],
    trophies: DataImportResult['trophies'] = [],
  ): DataImportResult => ({
    settings: false,
    collections: 1,
    favouriteLists: 0,
    histories: 0,
    datedCollections,
    trophies,
  })
  const OUTCOMES = result(
    [
      { mode: ROTW, dated: 'replaced', setAside: 'C:\\s\\a.json', wonAsTrophy: false },
      { mode: EXP_HC, dated: 'none', setAside: 'C:\\s\\b.json', wonAsTrophy: true },
      { mode: { gameKind: 'rotw', hardcore: true }, dated: 'restored', setAside: null, wonAsTrophy: false },
    ],
    [{ mode: ROTW, trophiesAdded: 2 }],
  )

  /** importe le fichier de l'inspection `i`, l'import répondant `r` ; renvoie le texte du toast */
  async function toastOf(r: DataImportResult, i = inspection()) {
    vi.spyOn(api, 'importData').mockResolvedValue(r)
    const w = open(i)
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    return store.toasts.map((t) => t.text)
  }

  it('dit, par mode, ce qu’est devenue la collection datée', async () => {
    expect(await toastOf(OUTCOMES)).toEqual([
      `${DONE} Game mode Reign of the Warlock, Softcore. The dated collection in progress is replaced. ` +
        'It was set aside in C:\\s\\a.json. Trophies added: 2. ' +
        'Game mode Expansion, Hardcore. The dated collection in progress was already won: a trophy has its start ' +
        'date. It is ended. It was set aside in C:\\s\\b.json. ' +
        'Game mode Reign of the Warlock, Hardcore. The dated collection is put back.',
    ])
  })

  it('dit les trophées ajoutés avec les phrases de leur mode, ou seuls sans collection datée', async () => {
    const r = result(
      [
        { mode: ROTW, dated: 'replaced', setAside: 'C:\\s\\a.json', wonAsTrophy: false },
        { mode: { gameKind: 'rotw', hardcore: true }, dated: 'restored', setAside: null, wonAsTrophy: false },
      ],
      [
        { mode: EXP_HC, trophiesAdded: 1 },
        { mode: ROTW, trophiesAdded: 2 },
        { mode: { gameKind: 'rotw', hardcore: true }, trophiesAdded: 0 },
        { mode: { gameKind: 'expansion', hardcore: false }, trophiesAdded: 0 },
      ],
    )
    expect(await toastOf(r)).toEqual([
      `${DONE} Game mode Reign of the Warlock, Softcore. The dated collection in progress is replaced. ` +
        'It was set aside in C:\\s\\a.json. Trophies added: 2. ' +
        'Game mode Reign of the Warlock, Hardcore. The dated collection is put back. ' +
        'Game mode Expansion, Hardcore. Trophies added: 1.',
    ])
  })

  it('en français, les trophées ajoutés', async () => {
    vi.mocked(api.status).mockResolvedValue({ language: 'fr' } as Status)
    const [said] = await toastOf(result([], [{ mode: ROTW, trophiesAdded: 1 }]))
    expect(said).toMatch(/ Mode de jeu Reign of the Warlock, Softcore\. Trophées ajoutés : 1\.$/)
  })

  it('en français', async () => {
    vi.mocked(api.status).mockResolvedValue({ language: 'fr' } as Status)
    const [said] = await toastOf(result([{ mode: ROTW, dated: 'kept', setAside: null, wonAsTrophy: false }]))
    expect(said).toMatch(/ Mode de jeu Reign of the Warlock, Softcore\. La collection datée en cours est gardée\.$/)
  })

  it('réglage coupé : n’en dit rien', async () => {
    config.settings = { language: 'en', datedCollections: false } as Settings
    expect(await toastOf(OUTCOMES)).toEqual([DONE])
  })

  it('réglage coupé, choix demandé : dit ce qu’elles sont devenues', async () => {
    config.settings = { language: 'en', datedCollections: false } as Settings
    vi.spyOn(api, 'importData').mockResolvedValue(
      result([{ mode: ROTW, dated: 'kept', setAside: null, wonAsTrophy: false }], [{ mode: EXP_HC, trophiesAdded: 1 }]),
    )
    const w = open(inspection({ datedCollections: [dated({ currentStartedAt: OTHER_START, choiceRequired: true })] }))
    await w.get('.dated-choice input[value="keep"]').setValue()
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => t.text)).toEqual([
      `${DONE} Game mode Reign of the Warlock, Softcore. The dated collection in progress is kept. ` +
        'Game mode Expansion, Hardcore. Trophies added: 1.',
    ])
  })
})

describe('import', () => {
  const RESULT: DataImportResult = {
    settings: true,
    collections: 2,
    favouriteLists: 1,
    histories: 0,
    datedCollections: [],
    trophies: [],
  }

  it('Importer (danger) envoie le même fichier ; réussi, un toast donne les nombres, la fenêtre se ferme', async () => {
    const run = vi.spyOn(api, 'importData').mockResolvedValue(RESULT)
    const w = open()
    const ok = w.get('.actions .danger')
    expect(ok.text()).toBe('Import')
    await ok.trigger('click')
    await flushPromises()
    expect(run).toHaveBeenCalledWith(ZIP, undefined)
    // long, le message reste jusqu'à ce que l'utilisateur le ferme
    expect(store.toasts.map((t) => [t.kind, t.text, t.closable])).toEqual([
      ['ok', 'Data imported: settings replaced; collections: 2; favourite lists: 1; histories: 0.', true],
    ])
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('dit les réglages gardés quand le fichier n’en avait pas', async () => {
    vi.spyOn(api, 'importData').mockResolvedValue({ ...RESULT, settings: false })
    const w = open()
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    expect(store.toasts[0].text).toBe('Data imported: settings kept; collections: 2; favourite lists: 1; histories: 0.')
  })

  it('pendant l’import, les boutons sont désactivés et la fenêtre le dit', async () => {
    let done!: (r: DataImportResult) => void
    vi.spyOn(api, 'importData').mockReturnValue(new Promise((r) => (done = r)))
    const w = open()
    await w.get('.actions .danger').trigger('click')
    expect(w.get('.progress').text()).toBe('Importing the data…')
    expect(w.findAll<HTMLButtonElement>('.actions button').map((b) => b.element.disabled)).toEqual([true, true])
    done(RESULT)
    await flushPromises()
    expect(w.find('.progress').exists()).toBe(false)
  })

  it('refusé, le message reste dans la fenêtre, ouverte ; un nouvel essai l’efface', async () => {
    const run = vi
      .spyOn(api, 'importData')
      .mockRejectedValueOnce(new ApiError(500, 'DATA_IMPORT_WRITE_FAILED', 'Écriture impossible'))
    const w = open()
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    expect(w.get('.import-error.error-text').text()).toBe('Écriture impossible')
    expect(w.emitted('close')).toBeUndefined()
    expect(store.toasts).toEqual([])
    let done!: (r: DataImportResult) => void
    run.mockReturnValue(new Promise((r) => (done = r)))
    await w.get('.actions .danger').trigger('click')
    expect(w.find('.import-error').exists()).toBe(false)
    done(RESULT)
    await flushPromises()
  })

  it('refusé pendant la suppression d’un backup : le message du backend dans la fenêtre, qui reste ouverte', async () => {
    vi.spyOn(api, 'importData').mockRejectedValue(
      new ApiError(409, 'BACKUP_DELETION_RUNNING', 'A backup is being deleted.'),
    )
    const w = open()
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    expect(w.get('.import-error.error-text').text()).toBe('A backup is being deleted.')
    expect(w.emitted('close')).toBeUndefined()
  })
})
