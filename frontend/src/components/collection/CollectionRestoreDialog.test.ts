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
} from '../../api'
import { collection } from '../../collection'
import { dialog } from '../../dialogs'
import { formatDate, formatDay } from '../../i18n'
import { store } from '../../store'
import ButtonIcon from '../common/ButtonIcon.vue'
import CollectionRestoreDialog from './CollectionRestoreDialog.vue'
import source from './CollectionRestoreDialog.vue?raw'
import popWindow from '../common/PopWindow.vue?raw'

const STARTED = Date.UTC(2026, 10, 2, 9, 30)

/** readable backup of the collection, kept by the save backup of the given day */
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

/** unreadable backup of the collection */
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
 * dated collection and trophies of the mode shown, read by the tab: setting on, dated collection in progress started
 * at `started` (none if null)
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

/** current collection of the mode shown */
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

/** window mounted on the current collection `v`, the backups read being `copies` */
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
  // setting of the dated collections off: nothing of them is shown
  vi.spyOn(api, 'datedCollections').mockResolvedValue({
    enabled: false,
    total: 688,
    dated: { state: 'none', startedAt: null, endedAt: null, found: 0 },
    trophies: [],
    trophiesReadable: true,
  })
})

describe('CollectionRestoreDialog', { tags: ['component'] }, () => {
  it('lists the backups read, the most recent first: their date, the start and the finds', async () => {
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

  it('marks an unreadable backup, which cannot be chosen', async () => {
    const w = await open([unreadable('2026-12-19'), copy('2026-12-18', 1)])
    const [bad, good] = w.findAll<HTMLButtonElement>('.copy')
    expect(bad.get('.date').text()).toBe(formatDay('2026-12-19'))
    expect(bad.get('.error-text').text()).toBe('cannot be read')
    expect(bad.find('.summary').exists()).toBe(false)
    expect(bad.element.disabled).toBe(true)
    expect(good.element.disabled).toBe(false)
  })

  it('without a backup, says that no save backup holds the collection yet', async () => {
    const w = await open([])
    expect(w.find('.copy').exists()).toBe(false)
    expect(w.get('.empty').text()).toBe(
      'No backup holds the collection yet: it is copied at each save backup.',
    )
  })

  it('shows the loading while the backups are read', async () => {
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

  it('shows the message of a refused read', async () => {
    vi.spyOn(api, 'collectionCopies').mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Unreadable disk'))
    const w = mount(CollectionRestoreDialog, { props: { current: current() } })
    await flushPromises()
    expect(w.get('.error-text').text()).toBe('Unreadable disk')
    expect(w.find('.loading').exists()).toBe(false)
    expect(w.find('.empty').exists()).toBe(false)
  })

  it('takes the focus on Close, and closes with Close, Escape and a click outside the window', async () => {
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

describe('a list taller than the window', { tags: ['integration'] }, () => {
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

describe('dated collection and trophies of a backup', { tags: ['component'] }, () => {
  /** a readable backup that also holds a dated collection and trophies */
  const withDated = (over: Partial<CollectionBackup>) => ({ ...copy('2026-12-19', 52), ...over })

  it('tells the dated collection and the number of trophies that the backup holds', async () => {
    collection.dated = overview()
    const w = await open([withDated({ datedStartedAt: DATED_START, trophies: 2 })])
    expect(w.get('.copy .dated').text()).toBe(`dated collection started on ${formatDate(DATED_START)}`)
    expect(w.get('.copy .trophies').text()).toBe('trophies: 2')
    expect(w.find('.copy .won').exists()).toBe(false)
  })

  it('tells an unreadable dated collection and unreadable trophies', async () => {
    collection.dated = overview()
    const w = await open([withDated({ datedUnreadable: true, trophies: null })])
    expect(w.get('.copy .dated.error-text').text()).toBe('dated collection: cannot be read')
    expect(w.get('.copy .trophies.error-text').text()).toBe('trophies: cannot be read')
  })

  it('tells nothing more when the backup holds neither a dated collection nor a trophy', async () => {
    collection.dated = overview()
    const w = await open([copy('2026-12-19', 52)])
    expect(w.find('.copy .dated').exists()).toBe(false)
    expect(w.find('.copy .trophies').exists()).toBe(false)
  })

  /** parts of the second line of a backup, in the order shown: the dot "·" separates two facts */
  const parts = (w: Awaited<ReturnType<typeof open>>) =>
    w.findAll('.copy .extra > span').map((p) => (p.attributes('aria-hidden') === 'true' ? p.text() : p.classes()[0]))

  it.each([
    ['dated collection and trophies', { datedStartedAt: DATED_START, trophies: 2 }, ['dated', '·', 'trophies']],
    ['both unreadable', { datedUnreadable: true, trophies: null }, ['dated', '·', 'trophies']],
    ['dated collection alone', { datedStartedAt: DATED_START }, ['dated']],
    ['trophies alone, and the warning on its line', { trophies: 1, currentWonAsTrophy: true }, ['trophies', 'won']],
    [
      'both, then the warning without a dot',
      { datedStartedAt: DATED_START, trophies: 1, currentWonAsTrophy: true },
      ['dated', '·', 'trophies', 'won'],
    ],
  ] as const)('%s: a dot between two facts of the line, no more', async (_name, over, expected) => {
    collection.dated = overview(DATED_START)
    const w = await open([withDated(over)])
    expect(parts(w)).toEqual(expected)
  })

  it('warns that restoring it ends the dated collection in progress, already won', async () => {
    collection.dated = overview(DATED_START)
    const w = await open([withDated({ trophies: 1, currentWonAsTrophy: true })])
    expect(w.get('.copy .won').text()).toBe(
      'Restoring it ends the dated collection in progress: a trophy of this backup has its start date.',
    )
  })

  it.each([
    ['setting off', () => overview(null, { enabled: false })],
    ['dated collection the tab could not read', () => null],
  ])('%s: tells nothing of the dated collections', async (_name, read) => {
    collection.dated = read()
    const w = await open([withDated({ datedStartedAt: DATED_START, trophies: 2, currentWonAsTrophy: true })])
    expect(w.find('.copy .summary').exists()).toBe(true)
    expect(w.find('.copy .dated').exists()).toBe(false)
    expect(w.find('.copy .trophies').exists()).toBe(false)
    expect(w.find('.copy .won').exists()).toBe(false)
  })
})

describe('restore of a backup', { tags: ['component'] }, () => {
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

  /** waits for the confirmation dialog and answers it */
  async function answer(ok: boolean) {
    await vi.waitFor(() => expect(dialog.current).not.toBeNull())
    const d = dialog.current!
    d.resolve(ok ? '' : null)
    await flushPromises()
    return d
  }

  /** the confirmation asked when `c` is chosen, refused */
  async function confirmation(c: CollectionBackup, v: View) {
    const restore = vi.spyOn(api, 'restoreCollection')
    const w = await open([c], v)
    await w.get('.copy').trigger('click')
    const d = await answer(false)
    expect(restore).not.toHaveBeenCalled()
    expect(w.emitted('close')).toBeUndefined()
    return d
  }

  it('compares the backup with the current collection, set aside; refused, nothing is sent', async () => {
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

  it('warns when the backup has fewer finds than the current collection', async () => {
    const d = await confirmation(copy('2026-12-19', 12), current())
    expect(d.message).toMatch(/\. Warning: the backup holds fewer finds \(12\) than the current collection \(40\)\.$/)
  })

  it.each([
    ['not started', 'notStarted', 'not started'],
    ['unreadable', 'unreadable', 'cannot be read'],
  ] as const)('tells the current collection %s, without a warning', async (_name, state, said) => {
    const d = await confirmation(copy('2026-12-19', 0), current({ state, startedAt: null, found: 0 }))
    expect(d.message).toContain(`replaces the current collection (${said}).`)
    expect(d.message).not.toContain('Warning')
  })

  it('confirmed, restores the backup, reads the collection again, tells what was set aside and closes', async () => {
    const restore = vi.spyOn(api, 'restoreCollection').mockResolvedValue(RESTORED)
    vi.spyOn(api, 'collection').mockResolvedValue(current({ found: 52 }))
    const w = await open([copy('2026-12-19', 52)])
    await w.get('.copy').trigger('click')
    await answer(true)
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', undefined)
    expect(collection.view).toEqual(current({ found: 52 }))
    // long: the message stays until the user closes it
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

  it('without a replaced collection, only tells the restore', async () => {
    vi.spyOn(api, 'restoreCollection').mockResolvedValue({ ...RESTORED, setAside: null })
    vi.spyOn(api, 'collection').mockResolvedValue(current({ found: 52 }))
    const w = await open([copy('2026-12-19', 52)], current({ state: 'notStarted', startedAt: null, found: 0 }))
    await w.get('.copy').trigger('click')
    await answer(true)
    expect(store.toasts.map((t) => t.text)).toEqual([
      `Collection of the backup of ${formatDay('2026-12-19')} restored: 52 found.`,
    ])
  })

  it('during the restore, no backup can be chosen and the window says so', async () => {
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

  it('refused, shows the message in the window, which stays open; the next choice clears it', async () => {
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

  it('refused while a backup is deleted: the message of the backend in the window, which stays open', async () => {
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

describe('choice between two dated collections', { tags: ['component'] }, () => {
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
  /** readable backup that holds a dated collection started at `DATED_START` */
  const datedCopy = (over: Partial<CollectionBackup> = {}) => ({
    ...copy('2026-12-19', 52),
    datedStartedAt: DATED_START,
    ...over,
  })

  /** chooses the backup of `copies` and confirms the restore */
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

  it('asks which one to keep before sending: the chosen one is sent', async () => {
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
    expect(ok.getComponent(ButtonIcon).props('name')).toBe('restore')
    expect(ok.element.disabled).toBe(true)
    expect(w.get<HTMLButtonElement>('.copy').element.disabled).toBe(true)
    await choice.get('input[value="replace"]').setValue()
    expect(ok.element.disabled).toBe(false)
    await ok.trigger('click')
    await flushPromises()
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', 'replace')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('the question takes the focus: Escape still closes the window', async () => {
    collection.dated = overview(OTHER_START)
    vi.spyOn(api, 'restoreCollection')
    const w = await chooseAndConfirm([datedCopy()])
    expect(document.activeElement).toBe(w.get('.dated-choice input[value="keep"]').element)
  })

  it('choice sent, but refused again: the message of the backend, without asking again', async () => {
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

  it('Cancel restores nothing and gives the list back', async () => {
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

  it('each question starts without a choice made', async () => {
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

  it('the backend asks for the choice (setting off, state changed): the question, then the choice sent', async () => {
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
      'dated collection in progress that cannot be read',
      () => overview(null, { dated: { state: 'unreadable', startedAt: null, endedAt: null, found: 0 } }),
    ],
    [
      'dated collection in progress that is complete',
      () => overview(null, { dated: { state: 'complete', startedAt: OTHER_START, endedAt: OTHER_START, found: 688 } }),
    ],
  ])('also asks for a %s', async (_name, read) => {
    collection.dated = read()
    const restore = vi.spyOn(api, 'restoreCollection')
    const w = await chooseAndConfirm([datedCopy()])
    expect(w.find('.dated-choice').exists()).toBe(true)
    expect(restore).not.toHaveBeenCalled()
  })

  it.each([
    ['no dated collection in progress', () => overview(), datedCopy()],
    ['the same start date', () => overview(DATED_START), datedCopy()],
    ['a backup without a dated collection', () => overview(OTHER_START), datedCopy({ datedStartedAt: null })],
    [
      'an unreadable dated collection of the backup',
      () => overview(OTHER_START),
      datedCopy({ datedStartedAt: null, datedUnreadable: true }),
    ],
    ['the one in progress already won', () => overview(OTHER_START), datedCopy({ currentWonAsTrophy: true })],
    [
      'the one of the backup already a trophy',
      () => overview(OTHER_START, { trophies: [{ startedAt: DATED_START, endedAt: OTHER_START, found: 688 }] }),
      datedCopy(),
    ],
    ['the setting off', () => overview(null, { enabled: false }), datedCopy()],
    ['the dated collections unreadable', () => null, datedCopy()],
  ])('asks nothing for %s', async (_name, read, c) => {
    collection.dated = read()
    const restore = vi.spyOn(api, 'restoreCollection').mockResolvedValue(RESTORED)
    const w = await chooseAndConfirm([c])
    expect(w.find('.dated-choice').exists()).toBe(false)
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', undefined)
  })
})

describe('what the restore tells of the dated collection and of the trophies', { tags: ['component'] }, () => {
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

  /** restores a backup, the restore answering `r`; returns the text of the toast */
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

  it('tells the dated collection in progress replaced, where it was set aside and the trophies added', async () => {
    collection.dated = overview(DATED_START)
    const text = await toastOf(
      restored({ setAside: 'C:\\s\\c.json', dated: 'replaced', datedSetAside: 'C:\\s\\d.json', trophiesAdded: 2 }),
    )
    expect(text).toEqual([
      `${DONE} The collection it replaced was set aside in C:\\s\\c.json. ` +
        'The dated collection in progress is replaced. It was set aside in C:\\s\\d.json. Trophies added: 2.',
    ])
  })

  it('tells the dated collection in progress already won, without a trophy added', async () => {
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
  ] as const)('%i finds in %s: singular or plural', async (found, language, said) => {
    store.status = { ...store.status!, language }
    collection.dated = overview(null, { enabled: false })
    // the date follows the language of the interface
    expect(await toastOf(restored({ found }))).toEqual([said.replace('{date}', formatDay('2026-12-19'))])
  })

  it('setting off: tells nothing of the dated collections nor of the trophies', async () => {
    collection.dated = overview(null, { enabled: false })
    expect(await toastOf(restored({ dated: 'restored', trophiesAdded: 1 }))).toEqual([DONE])
  })

  it('setting off, choice asked by the backend: tells what became of the dated collection', async () => {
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
