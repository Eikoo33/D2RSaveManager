/** @module-tag component */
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
} from '../../api'
import { config } from '../../config'
import { formatDate } from '../../i18n'
import { store } from '../../store'
import DataImportDialog from './DataImportDialog.vue'

const EXPORTED = Date.UTC(2026, 11, 20, 14, 5)
const STARTED = Date.UTC(2026, 10, 2, 9, 30)
const CURRENT_START = Date.UTC(2026, 11, 1, 18, 0)
const ZIP = new File([new Uint8Array([80, 75, 3, 4])], 'export.zip', { type: 'application/zip' })

const ROTW = { gameKind: 'rotw', hardcore: false } as const
const EXP_HC = { gameKind: 'expansion', hardcore: true } as const

/** imported collection of `found` finds, the current collection of the mode being started with `current` */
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
  // readings that follow an import that has written
  vi.spyOn(api, 'settings').mockResolvedValue({ language: 'en', settingsVersion: 1 } as Settings)
  vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion: 1 } as BackupOverview)
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
})

describe('content of the file', () => {
  it('gives the name of the file, the date and the version of the export, then the two rules of the import', () => {
    const w = open()
    expect(w.get('[role="dialog"] h3').text()).toBe('Import data')
    expect(w.get('.file-name').text()).toBe('export.zip')
    expect(w.get('.origin').text()).toBe(`Export of ${formatDate(EXPORTED)}, made by D2R Save Manager 1.4.0.`)
    expect(w.get('.replaces').text()).toBe(
      'The files listed replace those of the application, without a copy of what they replace. ' +
        'What the file does not hold is kept.',
    )
  })

  it('says whether the settings are replaced, paths included, or kept', async () => {
    const w = open()
    const row = () => w.findAll('.settings li > *').map((part) => part.text())
    expect(w.get('.settings h4').text()).toBe('Settings')
    expect(row()).toEqual([
      'Settings',
      'replace the current settings',
      'the paths of another computer are imported as they are',
    ])
    await w.setProps({ inspection: inspection({ settings: false }) })
    expect(row()).toEqual(['Settings', 'not in the file: the current settings are kept'])
    store.status = { language: 'fr' } as Status
    await flushPromises()
    expect(row()).toEqual(['Réglages', 'absents du fichier : les réglages actuels sont gardés'])
  })

  it('compares each collection with the one of the mode, started, not started or unreadable', () => {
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
    // nothing to replace where no collection is started
    expect(rows.map((r) => r.find('.fate').exists())).toEqual([true, false, true])
  })

  it.each([
    ['another start and another count', 52, CURRENT_START, 40, true],
    ['another start', 40, CURRENT_START, 40, true],
    ['another count', 52, STARTED, 40, true],
    ['the same start and the same count', 40, STARTED, 40, false],
  ])('%s: says whether the imported collection replaces the current one', (_name, found, start, current, replaces) => {
    const w = open(
      inspection({
        collections: [
          { mode: ROTW, startedAt: STARTED, found, current: { state: 'started', startedAt: start, found: current } },
        ],
      }),
    )
    const fate = w.find('.collections li .fate.replaced')
    expect(fate.exists() && fate.text()).toBe(replaces && 'replaces the current one')
  })

  it('warns when an imported collection has fewer finds than the current one', () => {
    const w = open(inspection({ collections: [started(12, 40)] }))
    expect(w.get('.collections li .fewer').text()).toBe(
      'Warning: the imported collection holds fewer finds (12) than the current one (40).',
    )
  })

  it('marks each favourite list and each history as replaced or new', () => {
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

  it('stresses what is replaced, not what is new or kept', () => {
    const w = open(
      inspection({
        favouriteLists: [
          { mode: ROTW, name: 'Runes', exists: true },
          { mode: EXP_HC, name: 'Build', exists: false },
        ],
        histories: [{ history: 'scans', exists: true }],
        datedCollections: [dated(), dated({ mode: EXP_HC, currentStartedAt: DATED_START })],
        trophies: [{ mode: ROTW, trophies: 1, trophiesAdded: 1 }],
      }),
    )
    expect(w.findAll('.fate.replaced').map((fate) => fate.text())).toEqual([
      'replace the current settings',
      'replaces the one in progress, which has the same start date',
      'replaces the existing list',
      'replaces the current history',
    ])
  })

  it('without a collection, list or history, does not show their parts', () => {
    const w = open()
    expect(w.find('.collections').exists()).toBe(false)
    expect(w.find('.lists').exists()).toBe(false)
    expect(w.find('.histories').exists()).toBe(false)
  })
})

describe('closing without an import', () => {
  it('focuses Cancel; Cancel, Escape and a click outside close without sending anything', async () => {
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

  it('opens at the top: Cancel takes the focus without scrolling; the title and the buttons stay visible', () => {
    const focus = vi.spyOn(HTMLElement.prototype, 'focus')
    const w = open()
    expect(focus).toHaveBeenCalledOnce()
    expect(focus.mock.contexts[0]).toBe(w.get('.actions .cancel').element)
    expect(focus).toHaveBeenCalledWith({ preventScroll: true })
    // the content scrolls alone; the title strip and the foot (buttons, progress, refusal) are outside it
    const body = w.get('.dialog > .dialog-body')
    expect(body.find('h3').exists()).toBe(false)
    expect(w.find('.dialog > h3').exists()).toBe(true)
    expect(body.find('.origin').exists()).toBe(true)
    expect(body.find('.replaces').exists()).toBe(true)
    expect(body.find('.actions').exists()).toBe(false)
    expect(w.find('.dialog > .dialog-foot > .actions').exists()).toBe(true)
  })

  it('does not pass Escape on to the window that contains it', async () => {
    const outer = vi.fn()
    const w = open()
    w.element.parentElement!.addEventListener('keydown', outer)
    await w.get('.dialog').trigger('keydown', { key: 'Escape' })
    expect(outer).not.toHaveBeenCalled()
  })
})

const DATED_START = Date.UTC(2026, 11, 5, 20, 0)
const OTHER_START = Date.UTC(2026, 10, 20, 8, 0)

/** dated collection of a mode brought by the zip, started at `DATED_START`, without a current dated collection */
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

describe('dated collections of the file', () => {
  it('says, per mode, the dated collection of the file and what becomes of it', () => {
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
        'your choice above',
      ],
      [
        'Reign of the Warlock, Hardcore',
        `imported: started on ${formatDate(DATED_START)}`,
        'your choice above',
      ],
      [
        'Expansion, Softcore',
        `imported: started on ${formatDate(DATED_START)}`,
        'not put back: a trophy has its start date',
      ],
    ])
    expect(rows.map((r) => r.find('.in-progress').exists() && r.get('.in-progress').text())).toEqual([
      false,
      `another one is in progress, started on ${formatDate(OTHER_START)}`,
      'another one is in progress and cannot be read',
      false,
    ])
    expect(w.find('.dated .won').exists()).toBe(false)
  })

  it('does not stress a dated collection that is not put back, even with the start date of the one in progress', () => {
    const w = open(inspection({ datedCollections: [dated({ currentStartedAt: DATED_START, alreadyTrophy: true })] }))
    const fate = w.get('.dated li .fate')
    expect([fate.text(), fate.classes()]).toEqual(['not put back: a trophy has its start date', ['fate']])
  })

  it('says that the current dated collection with the same start date is replaced', () => {
    const w = open(inspection({ datedCollections: [dated({ currentStartedAt: DATED_START })] }))
    expect(w.get('.dated li .fate').text()).toBe('replaces the one in progress, which has the same start date')
  })

  it('warns that the current dated collection ends, even when the file only brings trophies', () => {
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

  it('without a dated collection in the file, says nothing of it', () => {
    expect(open().find('.dated').exists()).toBe(false)
  })

  it.each([
    ['setting off', () => (config.settings = { language: 'en', datedCollections: false } as Settings)],
    ['settings not read yet', () => (config.settings = null)],
  ])('%s: says nothing of the dated collections', (_name, set) => {
    set()
    expect(open(inspection({ datedCollections: [dated()] })).find('.dated').exists()).toBe(false)
  })
})

describe('trophies of the file', () => {
  /** lines of the part of the trophies: mode, number of the file, new ones */
  const rows = (w: ReturnType<typeof open>) =>
    w.findAll('.trophies li').map((r) => [r.get('.mode').text(), r.get('.count').text(), r.get('.fate').text()])

  it('says, per mode, the trophies of the file and how many are new, even without a dated collection', () => {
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

  it('in French, in the singular and in the plural', async () => {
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

  it('does not show a mode without a trophy in the file, nor the part when none has any', () => {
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
    ['setting off', () => (config.settings = { language: 'en', datedCollections: false } as Settings)],
    ['settings not read yet', () => (config.settings = null)],
  ])('%s: says nothing of the trophies', (_name, set) => {
    set()
    const w = open(inspection({ trophies: [{ mode: ROTW, trophies: 3, trophiesAdded: 2 }] }))
    expect(w.find('.trophies').exists()).toBe(false)
  })
})

describe('choice between the dated collections of the file and the current ones', () => {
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

  it('one choice for the whole file, asked before the import: the answer goes with it', async () => {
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

  it('asks the question under the warning, above what the file holds', () => {
    const body = open(CONFLICT).get('.dialog-body').element
    expect([...body.children].map((part) => part.classList[0])).toEqual([
      'origin-lines',
      'replaces',
      'dated-choice',
      'settings',
      'dated',
    ])
  })

  it('says at the left of the buttons why Import is disabled, until the choice is made', async () => {
    const w = open(CONFLICT)
    const reason = w.get('.dialog-foot .actions .waiting')
    expect(reason.text()).toBe('Choose which dated collections you keep.')
    expect(w.get('.actions .danger').attributes('aria-describedby')).toBe(reason.attributes('id'))
    store.status = { language: 'fr' } as Status
    await flushPromises()
    expect(reason.text()).toBe('Choisissez les collections datées à garder.')
    await w.get('input[value="keep"]').setValue()
    expect(w.find('.waiting').exists()).toBe(false)
    expect(w.get('.actions .danger').attributes('aria-describedby')).toBeUndefined()
  })

  it('setting off: the choice is still asked, without the rest of the dated collections', () => {
    config.settings = { language: 'en', datedCollections: false } as Settings
    const w = open(CONFLICT)
    expect(w.find('.dated').exists()).toBe(false)
    expect(w.find('.dated-choice').exists()).toBe(true)
    expect(w.get<HTMLButtonElement>('.actions .danger').element.disabled).toBe(true)
  })

  it('the backend asks for the choice (state changed): the question comes, then the choice goes', async () => {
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

  it('the question asked by the backend takes the focus', async () => {
    vi.spyOn(api, 'importData').mockRejectedValue(new ApiError(409, 'DATED_COLLECTION_CHOICE_REQUIRED', 'Choose.'))
    const w = open(inspection({ datedCollections: [dated()] }))
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    expect(document.activeElement).toBe(w.get('.dated-choice input[value="keep"]').element)
    // the question comes in the content that scrolls, and comes into view by taking the focus
    expect(w.find('.dialog-body .dated-choice').exists()).toBe(true)
  })

  it('choice sent, but refused again: the message of the backend', async () => {
    vi.spyOn(api, 'importData').mockRejectedValue(new ApiError(409, 'DATED_COLLECTION_CHOICE_REQUIRED', 'Choose.'))
    const w = open(CONFLICT)
    await w.get('.dated-choice input[value="keep"]').setValue()
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    expect(w.get('.import-error.error-text').text()).toBe('Choose.')
  })

  it('no choice asked when no current dated collection is in conflict', () => {
    const w = open(inspection({ datedCollections: [dated()] }))
    expect(w.find('.dated-choice').exists()).toBe(false)
    expect(w.find('.waiting').exists()).toBe(false)
    expect(w.get<HTMLButtonElement>('.actions .danger').element.disabled).toBe(false)
  })
})

describe('what the import says of the dated collections', () => {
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

  /** imports the file of the inspection `i`, the import answering `r`; returns the text of the toast */
  async function toastOf(r: DataImportResult, i = inspection()) {
    vi.spyOn(api, 'importData').mockResolvedValue(r)
    const w = open(i)
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    return store.toasts.map((t) => t.text)
  }

  it('says, per mode, what became of the dated collection', async () => {
    expect(await toastOf(OUTCOMES)).toEqual([
      `${DONE} Game mode Reign of the Warlock, Softcore. The dated collection in progress is replaced. ` +
        'It was set aside in C:\\s\\a.json. Trophies added: 2. ' +
        'Game mode Expansion, Hardcore. The dated collection in progress was already won: a trophy has its start ' +
        'date. It is ended. It was set aside in C:\\s\\b.json. ' +
        'Game mode Reign of the Warlock, Hardcore. The dated collection is put back.',
    ])
  })

  it('says the added trophies with the sentences of their mode, or alone without a dated collection', async () => {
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

  it('in French, the added trophies', async () => {
    vi.mocked(api.status).mockResolvedValue({ language: 'fr' } as Status)
    const [said] = await toastOf(result([], [{ mode: ROTW, trophiesAdded: 1 }]))
    expect(said).toMatch(/ Mode de jeu Reign of the Warlock, Softcore\. Trophées ajoutés : 1\.$/)
  })

  it('in French', async () => {
    vi.mocked(api.status).mockResolvedValue({ language: 'fr' } as Status)
    const [said] = await toastOf(result([{ mode: ROTW, dated: 'kept', setAside: null, wonAsTrophy: false }]))
    expect(said).toMatch(/ Mode de jeu Reign of the Warlock, Softcore\. La collection datée en cours est gardée\.$/)
  })

  it('setting off: says nothing of them', async () => {
    config.settings = { language: 'en', datedCollections: false } as Settings
    expect(await toastOf(OUTCOMES)).toEqual([DONE])
  })

  it('setting off, choice asked: says what became of them', async () => {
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

  it('Import (danger) sends the same file; on success, a toast gives the numbers and the window closes', async () => {
    const run = vi.spyOn(api, 'importData').mockResolvedValue(RESULT)
    const w = open()
    const ok = w.get('.actions .danger')
    expect(ok.text()).toBe('Import')
    await ok.trigger('click')
    await flushPromises()
    expect(run).toHaveBeenCalledWith(ZIP, undefined)
    // long, the message stays until the user closes it
    expect(store.toasts.map((t) => [t.kind, t.text, t.closable])).toEqual([
      ['ok', 'Data imported: settings replaced; collections: 2; favourite lists: 1; histories: 0.', true],
    ])
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('says that the settings are kept when the file had none', async () => {
    vi.spyOn(api, 'importData').mockResolvedValue({ ...RESULT, settings: false })
    const w = open()
    await w.get('.actions .danger').trigger('click')
    await flushPromises()
    expect(store.toasts[0].text).toBe('Data imported: settings kept; collections: 2; favourite lists: 1; histories: 0.')
  })

  it('during the import, the buttons are disabled and the window says so', async () => {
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

  it('refused, the message stays in the open window; a new try clears it', async () => {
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

  it('refused during the deletion of a backup: the message of the backend in the open window', async () => {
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
