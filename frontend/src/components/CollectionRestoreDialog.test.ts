import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type CollectionBackup, type CollectionRestored, type CollectionView as View, type Status } from '../api'
import { collection } from '../collection'
import { dialog } from '../dialogs'
import { formatDate, formatDay } from '../i18n'
import { store } from '../store'
import CollectionRestoreDialog from './CollectionRestoreDialog.vue'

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
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([
      [
        'ok',
        `Collection of the backup of ${formatDay('2026-12-19')} restored: 52 found. ` +
          'The collection it replaced was set aside in C:\\data\\set-aside\\c.json.',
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
