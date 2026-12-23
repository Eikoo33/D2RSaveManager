import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CollectionBackup,
  type CollectionRestored,
  type CollectionView as View,
  type DatedCollections,
  type Status,
} from '../api'
import { collection } from '../collection'
import { dialog } from '../dialogs'
import { formatDate, formatDay } from '../i18n'
import { store } from '../store'
import CollectionRestoreDialog from './CollectionRestoreDialog.vue'
import source from './CollectionRestoreDialog.vue?raw'
import popWindow from './PopWindow.vue?raw'

const STARTED = Date.UTC(2026, 10, 2, 9, 30)

/** copie lisible de la collection, gardée par la copie du jour donné */
const copy = (date: string, found: number): CollectionBackup => ({
  day: `${date.replaceAll('-', '')}-ROTW`,
  date,
  readable: true,
  startedAt: STARTED,
  found,
  datedStartedAt: null,
  datedUnreadable: false,
  trophies: 0,
  currentWonAsTrophy: false,
})

/** copie illisible de la collection */
const unreadable = (date: string): CollectionBackup => ({
  day: `${date.replaceAll('-', '')}-ROTW`,
  date,
  readable: false,
  startedAt: null,
  found: null,
  datedStartedAt: null,
  datedUnreadable: false,
  trophies: 0,
  currentWonAsTrophy: false,
})

const DATED_START = Date.UTC(2026, 11, 5, 20, 0)

/**
 * collection datée et trophées du mode affiché, lus par l'onglet : réglage actif, collection datée en cours commencée
 * à `started` (aucune si null)
 */
function overview(started: number | null = null, over: Partial<DatedCollections> = {}): DatedCollections {
  return {
    enabled: true,
    total: 688,
    dated: { state: started === null ? 'none' : 'inProgress', startedAt: started, endedAt: null, found: 3 },
    trophies: [],
    trophiesReadable: true,
    ...over,
  }
}

/** collection actuelle du mode affiché */
function current(over: Partial<View> = {}): View {
  return {
    gameMode: { gameKind: 'rotw', hardcore: false },
    state: 'started',
    startedAt: Date.UTC(2026, 11, 1, 18, 0),
    found: 40,
    total: 688,
    novelties: 0,
    originLabels: { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' },
    categories: [],
    lastFinds: [],
    progress: [],
    ...over,
  }
}

/** fenêtre montée sur la collection actuelle `v`, les copies lues étant `copies` */
async function open(copies: CollectionBackup[], v: View = current()) {
  vi.spyOn(api, 'collectionCopies').mockResolvedValue(copies)
  const w = mount(CollectionRestoreDialog, { props: { current: v }, attachTo: document.body })
  await flushPromises()
  return w
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en', collectionNovelties: 0, gameMode: { gameKind: 'rotw', hardcore: false } } as Status
  store.toasts.splice(0)
  dialog.current = null
  collection.view = null
  collection.error = null
  collection.choice = { which: 'global' }
  collection.dated = null
  // réglage des collections datées coupé : rien d'elles ne se montre
  vi.spyOn(api, 'datedCollections').mockResolvedValue({
    enabled: false,
    total: 688,
    dated: { state: 'none', startedAt: null, endedAt: null, found: 0 },
    trophies: [],
    trophiesReadable: true,
  })
})

describe('CollectionRestoreDialog', () => {
  it('liste les copies lues, la plus récente d’abord : leur date, le début et les trouvailles', async () => {
    const w = await open([copy('2026-12-19', 52), copy('2026-12-18', 1)])
    expect(w.get('[role="dialog"] h3').text()).toBe('Restore a backup of the collection')
    expect(w.get('.intro').text()).toBe(
      'Each save backup keeps the collection of this game mode, as it was that day. ' +
        'Choose the backup to put back.',
    )
    expect(w.findAll('.copy').map((c) => [c.get('.date').text(), c.get('.summary').text()])).toEqual([
      [formatDay('2026-12-19'), `started on ${formatDate(STARTED)}, 52 found`],
      [formatDay('2026-12-18'), `started on ${formatDate(STARTED)}, 1 found`],
    ])
  })

  it('marque une copie illisible, qui ne peut pas être choisie', async () => {
    const w = await open([unreadable('2026-12-19'), copy('2026-12-18', 1)])
    const [bad, good] = w.findAll<HTMLButtonElement>('.copy')
    expect(bad.get('.date').text()).toBe(formatDay('2026-12-19'))
    expect(bad.get('.error-text').text()).toBe('cannot be read')
    expect(bad.find('.summary').exists()).toBe(false)
    expect(bad.element.disabled).toBe(true)
    expect(good.element.disabled).toBe(false)
  })

  it('sans copie, dit qu’aucune copie des sauvegardes ne garde encore la collection', async () => {
    const w = await open([])
    expect(w.find('.copy').exists()).toBe(false)
    expect(w.get('.empty').text()).toBe(
      'No backup holds the collection yet: it is copied at each save backup.',
    )
  })

  it('montre le chargement tant que les copies sont lues', async () => {
    let done!: (v: CollectionBackup[]) => void
    vi.spyOn(api, 'collectionCopies').mockReturnValue(new Promise((r) => (done = r)))
    const w = mount(CollectionRestoreDialog, { props: { current: current() } })
    await flushPromises()
    expect(w.get('.loading').text()).toBe('Loading…')
    expect(w.find('.empty').exists()).toBe(false)
    done([copy('2026-12-19', 52)])
    await flushPromises()
    expect(w.find('.loading').exists()).toBe(false)
    expect(w.findAll('.copy')).toHaveLength(1)
  })

  it('montre le message d’une lecture refusée', async () => {
    vi.spyOn(api, 'collectionCopies').mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Disque illisible'))
    const w = mount(CollectionRestoreDialog, { props: { current: current() } })
    await flushPromises()
    expect(w.get('.error-text').text()).toBe('Disque illisible')
    expect(w.find('.loading').exists()).toBe(false)
    expect(w.find('.empty').exists()).toBe(false)
  })

  it('prend le focus sur Fermer, et se ferme par Fermer, par Échap et par un clic hors de la fenêtre', async () => {
    const w = await open([])
    const close = w.get<HTMLButtonElement>('.actions button')
    expect(close.text()).toBe('Close')
    expect(document.activeElement).toBe(close.element)
    await close.trigger('click')
    await w.get('.dialog').trigger('keydown', { key: 'Escape' })
    await w.get('.dialog').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(2)
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(3)
  })
})

describe('a list taller than the window', () => {
  /** more backups than a window 600 px high can show, none of them readable: no row can take the focus */
  const long = Array.from({ length: 30 }, (_, i) => unreadable(`2026-11-${String(30 - i).padStart(2, '0')}`))

  /** body of a rule of the style of a component; its selector is at the start of a line */
  const rule = (component: string, selector: string) => component.split(`\n${selector} {`)[1].split('}')[0]

  it('scrolls with the content of the window, between its title and its button', async () => {
    const w = await open(long)
    const content = w.get('.dialog-body')
    expect(content.findAll('.copies .copy')).toHaveLength(30)
    expect(content.find('.dialog-title').exists()).toBe(false)
    expect(content.find('.actions').exists()).toBe(false)
    expect(rule(popWindow, '.dialog-body')).toContain('overflow: auto;')
  })

  // a block that shrinks to the room left hides its last rows, and the content has nothing to scroll
  it('keeps its whole height and hides none of its rows', () => {
    expect(rule(popWindow, '.dialog-body > :slotted(*)')).toContain('flex-shrink: 0;')
    expect(rule(source, '.copies')).not.toMatch(/overflow|height/)
  })

  // the arrows scroll the content around the element that has the focus
  it('takes the focus with Tab, even when no backup can be chosen, under a name and with an outline', async () => {
    const w = await open(long)
    await w.get('.actions button').trigger('keydown', { key: 'Tab' })
    const list = w.get('ul.copies')
    expect(document.activeElement).toBe(list.element)
    expect(list.attributes('aria-label')).toBe('Restore a backup of the collection')
    expect(rule(source, '.copies:focus-visible')).toContain('outline: 2px solid var(--gold);')
  })
})

describe('collection datée et trophées d’une copie', () => {
  /** une copie lisible qui garde aussi une collection datée et des trophées */
  const withDated = (over: Partial<CollectionBackup>) => ({ ...copy('2026-12-19', 52), ...over })

  it('dit la collection datée et le nombre de trophées que garde la copie', async () => {
    collection.dated = overview()
    const w = await open([withDated({ datedStartedAt: DATED_START, trophies: 2 })])
    expect(w.get('.copy .dated').text()).toBe(`dated collection started on ${formatDate(DATED_START)}`)
    expect(w.get('.copy .trophies').text()).toBe('trophies: 2')
    expect(w.find('.copy .won').exists()).toBe(false)
  })

  it('dit une collection datée et des trophées illisibles', async () => {
    collection.dated = overview()
    const w = await open([withDated({ datedUnreadable: true, trophies: null })])
    expect(w.get('.copy .dated.error-text').text()).toBe('dated collection: cannot be read')
    expect(w.get('.copy .trophies.error-text').text()).toBe('trophies: cannot be read')
  })

  it('ne dit rien de plus quand la copie ne garde ni collection datée ni trophée', async () => {
    collection.dated = overview()
    const w = await open([copy('2026-12-19', 52)])
    expect(w.find('.copy .dated').exists()).toBe(false)
    expect(w.find('.copy .trophies').exists()).toBe(false)
  })

  /** parties de la seconde ligne d'une copie, dans l'ordre affiché : le point « · » sépare deux faits */
  const parts = (w: Awaited<ReturnType<typeof open>>) =>
    w.findAll('.copy .extra > span').map((p) => (p.attributes('aria-hidden') === 'true' ? p.text() : p.classes()[0]))

  it.each([
    ['collection datée et trophées', { datedStartedAt: DATED_START, trophies: 2 }, ['dated', '·', 'trophies']],
    ['les deux illisibles', { datedUnreadable: true, trophies: null }, ['dated', '·', 'trophies']],
    ['collection datée seule', { datedStartedAt: DATED_START }, ['dated']],
    ['trophées seuls, et l’avertissement sur sa ligne', { trophies: 1, currentWonAsTrophy: true }, ['trophies', 'won']],
    [
      'les deux, puis l’avertissement sans point',
      { datedStartedAt: DATED_START, trophies: 1, currentWonAsTrophy: true },
      ['dated', '·', 'trophies', 'won'],
    ],
  ] as const)('%s : un point entre deux faits de la ligne, pas plus', async (_name, over, expected) => {
    collection.dated = overview(DATED_START)
    const w = await open([withDated(over)])
    expect(parts(w)).toEqual(expected)
  })

  it('avertit que la restaurer finit la collection datée en cours, déjà gagnée', async () => {
    collection.dated = overview(DATED_START)
    const w = await open([withDated({ trophies: 1, currentWonAsTrophy: true })])
    expect(w.get('.copy .won').text()).toBe(
      'Restoring it ends the dated collection in progress: a trophy of this backup has its start date.',
    )
  })

  it.each([
    ['réglage coupé', () => overview(null, { enabled: false })],
    ['collection datée illisible pour l’onglet', () => null],
  ])('%s : ne dit rien des collections datées', async (_name, read) => {
    collection.dated = read()
    const w = await open([withDated({ datedStartedAt: DATED_START, trophies: 2, currentWonAsTrophy: true })])
    expect(w.find('.copy .summary').exists()).toBe(true)
    expect(w.find('.copy .dated').exists()).toBe(false)
    expect(w.find('.copy .trophies').exists()).toBe(false)
    expect(w.find('.copy .won').exists()).toBe(false)
  })
})

describe('restauration d’une copie', () => {
  const RESTORED: CollectionRestored = {
    day: '20261219-ROTW',
    startedAt: STARTED,
    found: 52,
    setAside: 'C:\\data\\set-aside\\c.json',
    dated: 'none',
    datedSetAside: null,
    datedWonAsTrophy: false,
    trophiesAdded: 0,
  }

  /** attend la boîte de confirmation et y répond */
  async function answer(ok: boolean) {
    await vi.waitFor(() => expect(dialog.current).not.toBeNull())
    const d = dialog.current!
    d.resolve(ok ? '' : null)
    await flushPromises()
    return d
  }

  /** la confirmation demandée en choisissant `c`, refusée */
  async function confirmation(c: CollectionBackup, v: View) {
    const restore = vi.spyOn(api, 'restoreCollection')
    const w = await open([c], v)
    await w.get('.copy').trigger('click')
    const d = await answer(false)
    expect(restore).not.toHaveBeenCalled()
    expect(w.emitted('close')).toBeUndefined()
    return d
  }

  it('compare la copie à la collection actuelle, mise de côté ; refusée, rien n’est envoyé', async () => {
    const d = await confirmation(copy('2026-12-19', 52), current())
    expect(d.title).toBe(`Restore the collection of the backup of ${formatDay('2026-12-19')}?`)
    expect(d.message).toBe(
      `The collection of the backup of ${formatDay('2026-12-19')} (started on ${formatDate(STARTED)}, 52 found) ` +
        `replaces the current collection (started on ${formatDate(Date.UTC(2026, 11, 1, 18, 0))}, 40 found). ` +
        'The current collection is not deleted: it is set aside in the set-aside folder of the application data ' +
        'folder.',
    )
    expect(d.okLabel).toBe('Restore')
    expect(d.danger).toBe(false)
  })

  it('avertit quand la copie a moins de trouvailles que la collection actuelle', async () => {
    const d = await confirmation(copy('2026-12-19', 12), current())
    expect(d.message).toMatch(/\. Warning: the backup holds fewer finds \(12\) than the current collection \(40\)\.$/)
  })

  it.each([
    ['pas commencée', 'notStarted', 'not started'],
    ['illisible', 'unreadable', 'cannot be read'],
  ] as const)('dit la collection actuelle %s, sans avertissement', async (_name, state, said) => {
    const d = await confirmation(copy('2026-12-19', 0), current({ state, startedAt: null, found: 0 }))
    expect(d.message).toContain(`replaces the current collection (${said}).`)
    expect(d.message).not.toContain('Warning')
  })

  it('confirmée, restaure la copie, relit la collection, dit la mise de côté et se ferme', async () => {
    const restore = vi.spyOn(api, 'restoreCollection').mockResolvedValue(RESTORED)
    vi.spyOn(api, 'collection').mockResolvedValue(current({ found: 52 }))
    const w = await open([copy('2026-12-19', 52)])
    await w.get('.copy').trigger('click')
    await answer(true)
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', undefined)
    expect(collection.view).toEqual(current({ found: 52 }))
    // long, le message reste jusqu'à ce que l'utilisateur le ferme
    expect(store.toasts.map((t) => [t.kind, t.text, t.closable])).toEqual([
      [
        'ok',
        `Collection of the backup of ${formatDay('2026-12-19')} restored: 52 found. ` +
          'The collection it replaced was set aside in C:\\data\\set-aside\\c.json.',
        true,
      ],
    ])
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('sans collection remplacée, dit seulement la restauration', async () => {
    vi.spyOn(api, 'restoreCollection').mockResolvedValue({ ...RESTORED, setAside: null })
    vi.spyOn(api, 'collection').mockResolvedValue(current({ found: 52 }))
    const w = await open([copy('2026-12-19', 52)], current({ state: 'notStarted', startedAt: null, found: 0 }))
    await w.get('.copy').trigger('click')
    await answer(true)
    expect(store.toasts.map((t) => t.text)).toEqual([
      `Collection of the backup of ${formatDay('2026-12-19')} restored: 52 found.`,
    ])
  })

  it('pendant la restauration, aucune copie ne peut être choisie et la fenêtre le dit', async () => {
    let done!: (v: typeof RESTORED) => void
    vi.spyOn(api, 'restoreCollection').mockReturnValue(new Promise((r) => (done = r)))
    vi.spyOn(api, 'collection').mockResolvedValue(current())
    const w = await open([copy('2026-12-19', 52)])
    await w.get('.copy').trigger('click')
    await answer(true)
    expect(w.get<HTMLButtonElement>('.copy').element.disabled).toBe(true)
    expect(w.get('.progress').text()).toBe('Restoring the collection…')
    done(RESTORED)
    await flushPromises()
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('refusée, montre le message dans la fenêtre, qui reste ouverte ; le choix suivant l’efface', async () => {
    vi.spyOn(api, 'restoreCollection').mockRejectedValue(
      new ApiError(409, 'BACKUP_RUNNING', 'A backup is running: wait for its end before restoring the collection.'),
    )
    const w = await open([copy('2026-12-19', 52)])
    await w.get('.copy').trigger('click')
    await answer(true)
    expect(w.get('.restore-error').text()).toBe(
      'A backup is running: wait for its end before restoring the collection.',
    )
    expect(w.get('.restore-error').classes()).toContain('error-text')
    expect(w.get<HTMLButtonElement>('.copy').element.disabled).toBe(false)
    expect(w.find('.progress').exists()).toBe(false)
    expect(w.emitted('close')).toBeUndefined()
    expect(store.toasts).toEqual([])
    await w.get('.copy').trigger('click')
    await answer(true)
    vi.mocked(api.restoreCollection).mockResolvedValue(RESTORED)
    vi.spyOn(api, 'collection').mockResolvedValue(current())
    await w.get('.copy').trigger('click')
    await vi.waitFor(() => expect(dialog.current).not.toBeNull())
    expect(w.find('.restore-error').exists()).toBe(true)
    dialog.current!.resolve('')
    await vi.waitFor(() => expect(w.find('.restore-error').exists()).toBe(false))
  })

  it('refusée pendant la suppression d’un backup : le message du backend dans la fenêtre, qui reste ouverte', async () => {
    vi.spyOn(api, 'restoreCollection').mockRejectedValue(
      new ApiError(409, 'BACKUP_DELETION_RUNNING', 'A backup is being deleted.'),
    )
    const w = await open([copy('2026-12-19', 52)])
    await w.get('.copy').trigger('click')
    await answer(true)
    expect(w.get('.restore-error.error-text').text()).toBe('A backup is being deleted.')
    expect(w.emitted('close')).toBeUndefined()
  })
})

describe('choix entre deux collections datées', () => {
  const OTHER_START = Date.UTC(2026, 10, 20, 8, 0)
  const RESTORED: CollectionRestored = {
    day: '20261219-ROTW',
    startedAt: STARTED,
    found: 52,
    setAside: null,
    dated: 'kept',
    datedSetAside: null,
    datedWonAsTrophy: false,
    trophiesAdded: 0,
  }
  /** copie lisible qui garde une collection datée commencée à `DATED_START` */
  const datedCopy = (over: Partial<CollectionBackup> = {}) => ({
    ...copy('2026-12-19', 52),
    datedStartedAt: DATED_START,
    ...over,
  })

  /** choisit la copie de `copies` et confirme la restauration */
  async function chooseAndConfirm(copies: CollectionBackup[]) {
    const w = await open(copies)
    await w.get('.copy').trigger('click')
    await vi.waitFor(() => expect(dialog.current).not.toBeNull())
    dialog.current!.resolve('')
    await flushPromises()
    return w
  }

  beforeEach(() => {
    vi.spyOn(api, 'collection').mockResolvedValue(current())
  })

  it('demande laquelle garder avant d’envoyer : la choisie est envoyée', async () => {
    collection.dated = overview(OTHER_START)
    const restore = vi.spyOn(api, 'restoreCollection').mockResolvedValue(RESTORED)
    const w = await chooseAndConfirm([datedCopy()])
    expect(restore).not.toHaveBeenCalled()
    const choice = w.get('.dated-choice')
    expect(choice.get('.question').text()).toBe(
      `This backup holds a dated collection started on ${formatDate(DATED_START)}. ` +
        'Another dated collection is in progress. Which one do you keep?',
    )
    expect(choice.findAll('label').map((l) => l.text())).toEqual([
      'Keep the dated collection in progress',
      'Take the one of the backup. The one in progress is set aside.',
    ])
    const ok = choice.get<HTMLButtonElement>('.restore-choice')
    expect(ok.text()).toBe('Restore')
    expect(ok.element.disabled).toBe(true)
    expect(w.get<HTMLButtonElement>('.copy').element.disabled).toBe(true)
    await choice.get('input[value="replace"]').setValue()
    expect(ok.element.disabled).toBe(false)
    await ok.trigger('click')
    await flushPromises()
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', 'replace')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('la question prend le focus : Échap ferme toujours la fenêtre', async () => {
    collection.dated = overview(OTHER_START)
    vi.spyOn(api, 'restoreCollection')
    const w = await chooseAndConfirm([datedCopy()])
    expect(document.activeElement).toBe(w.get('.dated-choice input[value="keep"]').element)
  })

  it('choix envoyé, mais encore refusé : le message du backend, sans reposer la question', async () => {
    collection.dated = overview(OTHER_START)
    vi.spyOn(api, 'restoreCollection').mockRejectedValue(
      new ApiError(409, 'DATED_COLLECTION_CHOICE_REQUIRED', 'Choose which dated collection to keep.'),
    )
    const w = await chooseAndConfirm([datedCopy()])
    await w.get('.dated-choice input[value="keep"]').setValue()
    await w.get('.dated-choice .restore-choice').trigger('click')
    await flushPromises()
    expect(w.find('.dated-choice').exists()).toBe(false)
    expect(w.get('.restore-error.error-text').text()).toBe('Choose which dated collection to keep.')
  })

  it('Annuler ne restaure rien et rend la liste', async () => {
    collection.dated = overview(OTHER_START)
    const restore = vi.spyOn(api, 'restoreCollection')
    const w = await chooseAndConfirm([datedCopy()])
    const cancel = w.get('.dated-choice .cancel-choice')
    expect(cancel.text()).toBe('Cancel')
    await cancel.trigger('click')
    expect(w.find('.dated-choice').exists()).toBe(false)
    expect(w.get<HTMLButtonElement>('.copy').element.disabled).toBe(false)
    expect(restore).not.toHaveBeenCalled()
    expect(w.emitted('close')).toBeUndefined()
  })

  it('chaque question part sans choix fait', async () => {
    collection.dated = overview(OTHER_START)
    vi.spyOn(api, 'restoreCollection')
    const w = await chooseAndConfirm([datedCopy()])
    await w.get('.dated-choice input[value="keep"]').setValue()
    await w.get('.dated-choice .cancel-choice').trigger('click')
    await w.get('.copy').trigger('click')
    await vi.waitFor(() => expect(dialog.current).not.toBeNull())
    dialog.current!.resolve('')
    await flushPromises()
    expect(w.get<HTMLInputElement>('.dated-choice input[value="keep"]').element.checked).toBe(false)
    expect(w.get<HTMLButtonElement>('.restore-choice').element.disabled).toBe(true)
  })

  it('le backend demande le choix (réglage coupé, état changé) : la question vient, puis le choix part', async () => {
    collection.dated = overview(null, { enabled: false })
    const restore = vi
      .spyOn(api, 'restoreCollection')
      .mockRejectedValueOnce(
        new ApiError(409, 'DATED_COLLECTION_CHOICE_REQUIRED', 'Choose which dated collection to keep.'),
      )
      .mockResolvedValueOnce(RESTORED)
    const w = await chooseAndConfirm([datedCopy()])
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', undefined)
    expect(w.find('.restore-error').exists()).toBe(false)
    expect(w.find('.progress').exists()).toBe(false)
    await w.get('.dated-choice input[value="keep"]').setValue()
    await w.get('.dated-choice .restore-choice').trigger('click')
    await flushPromises()
    expect(restore).toHaveBeenLastCalledWith('20261219-ROTW', 'keep')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it.each([
    [
      'collection datée en cours illisible',
      () => overview(null, { dated: { state: 'unreadable', startedAt: null, endedAt: null, found: 0 } }),
    ],
    [
      'collection datée en cours complète',
      () => overview(null, { dated: { state: 'complete', startedAt: OTHER_START, endedAt: OTHER_START, found: 688 } }),
    ],
  ])('demande aussi pour une %s', async (_name, read) => {
    collection.dated = read()
    const restore = vi.spyOn(api, 'restoreCollection')
    const w = await chooseAndConfirm([datedCopy()])
    expect(w.find('.dated-choice').exists()).toBe(true)
    expect(restore).not.toHaveBeenCalled()
  })

  it.each([
    ['aucune collection datée en cours', () => overview(), datedCopy()],
    ['la même date de début', () => overview(DATED_START), datedCopy()],
    ['une copie sans collection datée', () => overview(OTHER_START), datedCopy({ datedStartedAt: null })],
    [
      'une collection datée de la copie illisible',
      () => overview(OTHER_START),
      datedCopy({ datedStartedAt: null, datedUnreadable: true }),
    ],
    ['celle en cours déjà gagnée', () => overview(OTHER_START), datedCopy({ currentWonAsTrophy: true })],
    [
      'celle de la copie déjà un trophée',
      () => overview(OTHER_START, { trophies: [{ startedAt: DATED_START, endedAt: OTHER_START, found: 688 }] }),
      datedCopy(),
    ],
    ['le réglage coupé', () => overview(null, { enabled: false }), datedCopy()],
    ['les collections datées illisibles', () => null, datedCopy()],
  ])('ne demande rien pour %s', async (_name, read, c) => {
    collection.dated = read()
    const restore = vi.spyOn(api, 'restoreCollection').mockResolvedValue(RESTORED)
    const w = await chooseAndConfirm([c])
    expect(w.find('.dated-choice').exists()).toBe(false)
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', undefined)
  })
})

describe('ce que dit la restauration de la collection datée et des trophées', () => {
  const DONE = `Collection of the backup of ${formatDay('2026-12-19')} restored: 52 found.`
  const restored = (over: Partial<CollectionRestored>): CollectionRestored => ({
    day: '20261219-ROTW',
    startedAt: STARTED,
    found: 52,
    setAside: null,
    dated: 'none',
    datedSetAside: null,
    datedWonAsTrophy: false,
    trophiesAdded: 0,
    ...over,
  })

  /** restaure une copie, la restauration répondant `r` ; renvoie le texte du toast */
  async function toastOf(r: CollectionRestored) {
    vi.spyOn(api, 'collection').mockResolvedValue(current())
    vi.spyOn(api, 'restoreCollection').mockResolvedValue(r)
    const w = await open([copy('2026-12-19', 52)])
    await w.get('.copy').trigger('click')
    await vi.waitFor(() => expect(dialog.current).not.toBeNull())
    dialog.current!.resolve('')
    await flushPromises()
    return store.toasts.map((t) => t.text)
  }

  it('dit la collection datée en cours remplacée, sa mise de côté et les trophées ajoutés', async () => {
    collection.dated = overview(DATED_START)
    const text = await toastOf(
      restored({ setAside: 'C:\\s\\c.json', dated: 'replaced', datedSetAside: 'C:\\s\\d.json', trophiesAdded: 2 }),
    )
    expect(text).toEqual([
      `${DONE} The collection it replaced was set aside in C:\\s\\c.json. ` +
        'The dated collection in progress is replaced. It was set aside in C:\\s\\d.json. Trophies added: 2.',
    ])
  })

  it('dit la collection datée en cours déjà gagnée, sans trophée ajouté', async () => {
    collection.dated = overview(DATED_START)
    const text = await toastOf(restored({ dated: 'restored', datedWonAsTrophy: true, datedSetAside: 'C:\\s\\d.json' }))
    expect(text).toEqual([
      `${DONE} The dated collection is put back. ` +
        'The dated collection in progress was already won: a trophy has its start date. It is ended. ' +
        'It was set aside in C:\\s\\d.json.',
    ])
  })

  it.each([
    [1, 'en', 'Collection of the backup of {date} restored: 1 found.'],
    [52, 'fr', 'Collection du backup du {date} restaurée : 52 trouvés.'],
    [1, 'fr', 'Collection du backup du {date} restaurée : 1 trouvé.'],
    [0, 'fr', 'Collection du backup du {date} restaurée : 0 trouvé.'],
  ] as const)('%i trouvailles en %s : singulier ou pluriel', async (found, language, said) => {
    store.status = { ...store.status!, language }
    collection.dated = overview(null, { enabled: false })
    // la date suit la langue de l'interface
    expect(await toastOf(restored({ found }))).toEqual([said.replace('{date}', formatDay('2026-12-19'))])
  })

  it('réglage coupé : ne dit rien des collections datées ni des trophées', async () => {
    collection.dated = overview(null, { enabled: false })
    expect(await toastOf(restored({ dated: 'restored', trophiesAdded: 1 }))).toEqual([DONE])
  })

  it('réglage coupé, choix demandé par le backend : dit ce qu’est devenue la collection datée', async () => {
    collection.dated = overview(null, { enabled: false })
    vi.spyOn(api, 'collection').mockResolvedValue(current())
    vi.spyOn(api, 'restoreCollection')
      .mockRejectedValueOnce(new ApiError(409, 'DATED_COLLECTION_CHOICE_REQUIRED', 'Choose.'))
      .mockResolvedValueOnce(restored({ dated: 'kept', trophiesAdded: 1 }))
    const w = await open([{ ...copy('2026-12-19', 52), datedStartedAt: DATED_START }])
    await w.get('.copy').trigger('click')
    await vi.waitFor(() => expect(dialog.current).not.toBeNull())
    dialog.current!.resolve('')
    await flushPromises()
    await w.get('.dated-choice input[value="keep"]').setValue()
    await w.get('.dated-choice .restore-choice').trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => t.text)).toEqual([
      `${DONE} The dated collection in progress is kept. Trophies added: 1.`,
    ])
  })
})
