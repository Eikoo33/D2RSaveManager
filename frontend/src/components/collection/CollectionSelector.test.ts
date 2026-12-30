/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type CollectionView, type DatedCollections, type Status } from '../../api'
import { collection } from '../../collection'
import { dialog } from '../../dialogs'
import { formatDate } from '../../i18n'
import { store } from '../../store'
import ButtonIcon from '../common/ButtonIcon.vue'
import CollectionSelector from './CollectionSelector.vue'

const STARTED = Date.UTC(2026, 11, 1, 10)
const TROPHY = { startedAt: Date.UTC(2026, 0, 1, 8), endedAt: Date.UTC(2026, 0, 4, 13, 30), found: 688 }

/** dated collection and trophies of the mode shown: by default, the setting on, no dated collection nor trophy */
const overview = (over: Partial<DatedCollections> = {}): DatedCollections => ({
  enabled: true,
  total: 688,
  dated: { state: 'none', startedAt: null, endedAt: null, found: 0 },
  trophies: [],
  trophiesReadable: true,
  ...over,
})

/** dated collection in the given state, and possibly trophies */
const dated = (state: DatedCollections['dated']['state'], trophies = [TROPHY]) =>
  overview({
    dated: {
      state,
      startedAt: state === 'unreadable' ? null : STARTED,
      endedAt: state === 'complete' ? Date.UTC(2026, 11, 20) : null,
      found: 4,
    },
    trophies,
  })

/** selector mounted on the dated collection read `d` */
async function open(d: DatedCollections | null) {
  collection.dated = d
  const w = mount(CollectionSelector, { attachTo: document.body })
  await flushPromises()
  return w
}

type Wrapper = Awaited<ReturnType<typeof open>>
const choices = (w: Wrapper) => w.findAll('.choices .choice')
const labels = (w: Wrapper) => choices(w).map((c) => c.text())
/** labels of the collections marked as the one shown */
const shown = (w: Wrapper) => w.findAll('.choices [aria-current="true"]').map((c) => c.text())
/** buttons under the list, each with whether it can be clicked */
const actions = (w: Wrapper) =>
  w.findAll('button:not(.choice)').map((b) => [b.text(), b.attributes('disabled') === undefined])
const help = (w: Wrapper) => w.findAll('.help').map((p) => p.text())

const RESTORE = 'Restore a backup…'
const DELETE = 'Delete the dated collection'

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = {
    language: 'en',
    collectionNovelties: 0,
    gameMode: { gameKind: 'rotw', hardcore: false },
  } as Status
  store.revision = 0
  store.toasts.splice(0)
  dialog.current = null
  collection.choice = { which: 'global' }
  collection.dated = null
  collection.view = { novelties: 0 } as CollectionView
  collection.error = null
  vi.spyOn(api, 'status').mockResolvedValue(store.status)
  // read again after a refusal: the same dated collection, the global collection without a new find
  vi.spyOn(api, 'datedCollections').mockImplementation(async () => collection.dated!)
  vi.spyOn(api, 'collection').mockResolvedValue({ novelties: 0 } as CollectionView)
})

describe('list of the collections', () => {
  const DATED_LABEL = `Dated collection, since ${formatDate(STARTED)}`
  const TROPHY_LABEL = `Trophy: ${formatDate(TROPHY.startedAt)} to ${formatDate(TROPHY.endedAt)} (3 d 5 h)`

  it('shows the global collection, the dated collection since its start, then each trophy', async () => {
    const w = await open(dated('inProgress'))
    expect(w.get('.choices-label').text()).toBe('Collection shown')
    expect(w.get('.choices').attributes('aria-label')).toBe('Collection shown')
    expect(labels(w)).toEqual(['Global collection', DATED_LABEL, TROPHY_LABEL])
    expect(shown(w)).toEqual(['Global collection'])
  })

  it('draws another icon for each kind of collection', async () => {
    const w = await open(dated('inProgress'))
    const icons = choices(w).map((c) => c.get('svg[aria-hidden="true"] path').attributes('d'))
    expect(new Set(icons).size).toBe(3)
  })

  it('marks a paused or complete dated collection', async () => {
    let w = await open(dated('paused', []))
    expect(labels(w)[1]).toBe(`${DATED_LABEL} (paused)`)
    w.unmount()
    w = await open(dated('complete', []))
    expect(labels(w)[1]).toBe(`${DATED_LABEL} (complete)`)
  })

  it('follows the language of the interface', async () => {
    store.status!.language = 'fr'
    const w = await open(dated('paused'))
    expect(w.get('.choices-label').text()).toBe('Collection affichée')
    expect(labels(w)).toEqual([
      'Collection globale',
      `Collection datée, depuis le ${formatDate(STARTED)} (en pause)`,
      `Trophée : du ${formatDate(TROPHY.startedAt)} au ${formatDate(TROPHY.endedAt)} (3 j 5 h)`,
    ])
  })

  it('does not offer an unreadable dated collection; the trophies stay', async () => {
    const w = await open(dated('unreadable'))
    expect(labels(w)).toEqual(['Global collection', TROPHY_LABEL])
  })

  it.each([
    ['nothing else can be shown', overview()],
    ['the dated collection is not read', null],
    ['the setting is off', overview({ ...dated('inProgress'), enabled: false })],
  ])('stays visible with the global collection alone when %s', async (_name, d) => {
    const w = await open(d)
    expect(labels(w)).toEqual(['Global collection'])
    expect(shown(w)).toEqual(['Global collection'])
  })

  it('shows the chosen collection', async () => {
    const w = await open(dated('inProgress'))
    const read = vi.mocked(api.collection)
    await choices(w)[2].trigger('click')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith({ which: 'trophy', started: TROPHY.startedAt })
    expect(shown(w)).toEqual([TROPHY_LABEL])
    await choices(w)[1].trigger('click')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith({ which: 'dated' })
    await choices(w)[0].trigger('click')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith({ which: 'global' })
  })

  it('does not read again the collection already shown, whose new finds would lose their mark', async () => {
    const w = await open(dated('inProgress'))
    await choices(w)[0].trigger('click')
    await flushPromises()
    expect(api.collection).not.toHaveBeenCalled()
  })
})

describe('restore and delete buttons', () => {
  const TO_SHOW_FIRST = 'To delete the dated collection, show it first.'
  const FROM_GLOBAL = 'A backup is restored from the global collection.'

  it('restores a backup from the global collection', async () => {
    const w = await open(dated('inProgress'))
    expect(actions(w)).toEqual([
      [RESTORE, true],
      [DELETE, false],
    ])
    expect(help(w)).toEqual([TO_SHOW_FIRST])
    expect(w.get('button.restore').getComponent(ButtonIcon).props('name')).toBe('restore')
    expect(w.get('button.delete').getComponent(ButtonIcon).props('name')).toBe('delete')
    await w.get('button.restore').trigger('click')
    expect(w.emitted('restore')).toHaveLength(1)
  })

  it.each(['inProgress', 'paused'] as const)('deletes the dated collection shown (%s)', async (state) => {
    collection.choice = { which: 'dated' }
    const w = await open(dated(state))
    expect(actions(w)).toEqual([
      [RESTORE, false],
      [DELETE, true],
    ])
    expect(help(w)).toEqual([FROM_GLOBAL])
  })

  it('has both disabled on a trophy, each with its reason', async () => {
    collection.choice = { which: 'trophy', started: TROPHY.startedAt }
    const w = await open(dated('inProgress'))
    expect(actions(w)).toEqual([
      [RESTORE, false],
      [DELETE, false],
    ])
    expect(help(w)).toEqual([FROM_GLOBAL, TO_SHOW_FIRST])
  })

  it('deletes an unreadable dated collection whatever the collection shown: it is not in the list', async () => {
    const w = await open(dated('unreadable'))
    expect(actions(w)).toEqual([
      [RESTORE, true],
      [DELETE, true],
    ])
    expect(help(w)).toEqual([])
  })

  it.each([
    ['there is none', overview(), 'There is no dated collection to delete.'],
    ['it is complete', dated('complete'), 'A complete dated collection cannot be deleted.'],
    ['it is not read', null, 'The dated collection has not been read.'],
    [
      'the setting is off',
      overview({ ...dated('inProgress'), enabled: false }),
      'The dated collections are turned off in the settings.',
    ],
  ])('tells why the dated collection cannot be deleted when %s', async (_name, d, text) => {
    const w = await open(d)
    expect(actions(w).slice(-2)).toEqual([
      [RESTORE, true],
      [DELETE, false],
    ])
    expect(help(w)).toEqual([text])
  })

  it.each([
    ['is not read', null, null],
    ['could not be read', { novelties: 0 } as CollectionView, 'Backend unreachable'],
  ])('restores nothing while the global collection %s', async (_name, view, error) => {
    collection.view = view
    collection.error = error
    const w = await open(dated('unreadable'))
    expect(actions(w)[0]).toEqual([RESTORE, false])
    expect(help(w)).toEqual(['A backup can be restored once the collection is read.'])
  })

  it('follows the language of the interface', async () => {
    store.status!.language = 'fr'
    collection.choice = { which: 'trophy', started: TROPHY.startedAt }
    let w = await open(dated('inProgress'))
    expect(actions(w).map(([text]) => text)).toEqual(['Restaurer un backup…', 'Supprimer la collection datée'])
    expect(help(w)).toEqual([
      'Un backup se restaure depuis la collection globale.',
      "Pour supprimer la collection datée, affichez-la d'abord.",
    ])
    w.unmount()
    collection.choice = { which: 'global' }
    collection.view = null
    const reasons: string[] = []
    for (const d of [overview(), dated('complete'), null, overview({ enabled: false })]) {
      w = await open(d)
      reasons.push(help(w)[1])
      expect(help(w)[0]).toBe('Un backup peut être restauré une fois la collection lue.')
      w.unmount()
    }
    expect(reasons).toEqual([
      "Il n'y a pas de collection datée à supprimer.",
      'Une collection datée complète ne peut pas être supprimée.',
      "La collection datée n'a pas été lue.",
      'Les collections datées sont désactivées dans les réglages.',
    ])
  })
})

describe('states of the dated collection', () => {
  const messages = (w: Wrapper) => w.findAll('p.state, p.error-text')

  it('in progress: neither a message nor a start button', async () => {
    const w = await open(dated('inProgress'))
    expect(messages(w)).toHaveLength(0)
    expect(w.find('button.start').exists()).toBe(false)
  })

  it('complete: tells that it becomes a trophy at the next scan', async () => {
    const w = await open(dated('complete'))
    expect(w.get('p.state').text()).toBe('The dated collection is complete. It becomes a trophy at the next scan.')
  })

  it('paused: tells that it resumes at the next scan that reads every save', async () => {
    const w = await open(dated('paused'))
    expect(w.get('p.state').text()).toBe(
      'The dated collection is paused. It resumes at the next scan that reads every save. ' +
        'What was found during the pause does not count.',
    )
  })

  it('unreadable: tells it as an error', async () => {
    const w = await open(dated('unreadable'))
    expect(w.get('p.error-text').text()).toBe('The dated collection cannot be read. It can only be deleted.')
  })

  it('tells as an error that the trophies cannot be read', async () => {
    const w = await open(overview({ trophiesReadable: false }))
    expect(w.get('p.error-text').text()).toBe('The trophies cannot be read.')
  })

  it.each([[null], [overview({ ...dated('paused'), enabled: false, trophiesReadable: false })]])(
    'tells nothing with the setting off or before the dated collection is read (%#)',
    async (d) => {
      const w = await open(d)
      expect(messages(w)).toHaveLength(0)
      expect(w.find('button.start').exists()).toBe(false)
    },
  )

  it('follows the language of the interface', async () => {
    store.status!.language = 'fr'
    let w = await open(dated('complete'))
    expect(w.get('p.state').text()).toBe('La collection datée est complète. Elle devient un trophée au prochain scan.')
    w.unmount()
    w = await open(dated('paused', []))
    expect(w.get('p.state').text()).toBe(
      'La collection datée est en pause. Elle reprend au prochain scan qui lit toutes les sauvegardes. ' +
        'Ce qui a été trouvé pendant la pause ne compte pas.',
    )
    w.unmount()
    w = await open(overview({ dated: dated('unreadable').dated, trophiesReadable: false }))
    expect(w.findAll('p.error-text').map((p) => p.text())).toEqual([
      'La collection datée est illisible. Elle peut seulement être supprimée.',
      'Les trophées sont illisibles.',
    ])
    w.unmount()
    w = await open(overview())
    expect(w.get('button.start').text()).toBe('Nouvelle collection datée')
  })
})

describe('new dated collection', () => {
  it('is offered by a framed text button when there is no dated collection', async () => {
    const w = await open(overview())
    const button = w.get('button.start')
    expect(button.text()).toBe('New dated collection')
    expect(button.getComponent(ButtonIcon).props('name')).toBe('newDated')
    expect(button.classes()).toEqual(['start', 'small'])
  })

  it('asks for a confirmation that tells what a dated collection is; refused, nothing starts', async () => {
    const start = vi.spyOn(api, 'startDatedCollection')
    const w = await open(overview())
    await w.get('button.start').trigger('click')
    const d = dialog.current!
    expect(d.title).toBe('Start a dated collection?')
    expect(d.message).toBe(
      'A dated collection counts only what you find from now on. Nothing the saves hold today counts. ' +
        'When it is complete, it becomes a trophy.',
    )
    expect(d.okLabel).toBe('Start')
    expect(d.danger).toBe(false)
    d.resolve(null)
    await flushPromises()
    expect(start).not.toHaveBeenCalled()
  })

  it('starts and is chosen once confirmed; the buttons wait for the answer', async () => {
    let done!: (v: { startedAt: number }) => void
    const start = vi.spyOn(api, 'startDatedCollection').mockReturnValue(new Promise((r) => (done = r)))
    const w = await open(overview())
    await w.get('button.start').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(start).toHaveBeenCalledOnce()
    expect(w.get('button.start').attributes('disabled')).toBeDefined()
    done({ startedAt: STARTED })
    await flushPromises()
    expect(collection.choice).toEqual({ which: 'dated' })
    expect(store.revision).toBe(1)
    expect(w.get('button.start').attributes('disabled')).toBeUndefined()
  })

  it('shows the message of the backend on a refusal, cleared by the next try', async () => {
    const start = vi
      .spyOn(api, 'startDatedCollection')
      .mockRejectedValueOnce(
        new ApiError(409, 'DATED_COLLECTION_UNREADABLE_SAVE', 'The save Archive/Lydia cannot be read.'),
      )
      .mockReturnValue(new Promise(() => {}))
    const w = await open(overview())
    await w.get('button.start').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(w.get('p.error-text').text()).toBe('The save Archive/Lydia cannot be read.')
    expect(collection.choice).toEqual({ which: 'global' })
    await w.get('button.start').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(start).toHaveBeenCalledTimes(2)
    expect(w.find('p.error-text').exists()).toBe(false)
  })

  it('reads the dated collection again on a refusal; a setting turned off elsewhere takes the start button away', async () => {
    vi.spyOn(api, 'startDatedCollection').mockRejectedValue(
      new ApiError(409, 'DATED_COLLECTIONS_TURNED_OFF', 'The dated collections are turned off.'),
    )
    vi.mocked(api.datedCollections).mockResolvedValue(overview({ enabled: false }))
    const w = await open(overview())
    await w.get('button.start').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(api.datedCollections).toHaveBeenCalledOnce()
    expect(w.find('button.start').exists()).toBe(false)
    expect(w.get('p.error-text').text()).toBe('The dated collections are turned off.')
    expect(help(w)).toEqual(['The dated collections are turned off in the settings.'])
  })

  it('drops the message of a refusal when the mode shown changes', async () => {
    vi.spyOn(api, 'startDatedCollection').mockRejectedValue(new ApiError(409, 'DATED_COLLECTION_NO_SAVES', 'No save.'))
    const w = await open(overview())
    await w.get('button.start').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(w.get('p.error-text').text()).toBe('No save.')
    store.status!.gameMode = { gameKind: 'expansion', hardcore: false }
    await flushPromises()
    expect(w.find('p.error-text').exists()).toBe(false)
  })

  it('follows the language of the interface', async () => {
    store.status!.language = 'fr'
    const w = await open(overview())
    await w.get('button.start').trigger('click')
    const d = dialog.current!
    expect([d.title, d.message, d.okLabel]).toEqual([
      'Commencer une collection datée ?',
      'Une collection datée compte seulement ce que vous trouvez à partir de maintenant. ' +
        "Rien de ce que les sauvegardes contiennent aujourd'hui ne compte. Une fois complète, elle devient un trophée.",
      'Commencer',
    ])
  })
})

describe('deletion of the dated collection', () => {
  const SET_ASIDE = 'C:\\data\\set-aside\\20261221\\dated-collection-ROTW-101500.json'

  // the button only works while the dated collection is shown
  beforeEach(() => (collection.choice = { which: 'dated' }))

  it('has a framed danger button', async () => {
    const w = await open(dated('inProgress'))
    expect(w.get('button.delete').classes()).toEqual(['delete', 'danger', 'small'])
  })

  it('asks for a danger confirmation: names the mode, tells that the finds and their dates are lost', async () => {
    const remove = vi.spyOn(api, 'deleteDatedCollection')
    const w = await open(dated('inProgress'))
    await w.get('button.delete').trigger('click')
    const d = dialog.current!
    expect(d.title).toBe('Delete the dated collection of Reign of the Warlock, Softcore?')
    expect(d.message).toBe(
      'Its finds and their dates will be lost. Its file is set aside in the data folder. ' +
        'The global collection and the trophies do not change.',
    )
    expect(d.okLabel).toBe('Delete')
    expect(d.danger).toBe(true)
    d.resolve(null)
    await flushPromises()
    expect(remove).not.toHaveBeenCalled()
  })

  it('tells that an unreadable one cannot be read and that its file is set aside', async () => {
    store.status!.gameMode = { gameKind: 'expansion', hardcore: true }
    const w = await open(dated('unreadable'))
    await w.get('button.delete').trigger('click')
    const d = dialog.current!
    expect(d.title).toBe('Delete the dated collection of Expansion, Hardcore?')
    expect(d.message).toBe(
      'It cannot be read. Its file is set aside in the data folder, then deleted. ' +
        'Its finds and their dates will be lost. The global collection and the trophies do not change.',
    )
    expect(d.danger).toBe(true)
  })

  it('deletes it once confirmed, tells the finds lost and where the file is set aside', async () => {
    const remove = vi.spyOn(api, 'deleteDatedCollection').mockResolvedValue({ found: 4, setAside: SET_ASIDE })
    const w = await open(dated('inProgress'))
    await w.get('button.delete').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(remove).toHaveBeenCalledOnce()
    expect(collection.choice).toEqual({ which: 'global' })
    expect(store.revision).toBe(1)
    // it gives a full path: it stays until the user closes it
    expect(store.toasts.map((t) => [t.kind, t.text, t.closable])).toEqual([
      ['ok', `Dated collection deleted: 4 finds lost. Its file was set aside in ${SET_ASIDE}.`, true],
    ])
  })

  it.each([
    [{ found: null, setAside: SET_ASIDE }, `Dated collection deleted. Its file was set aside in ${SET_ASIDE}.`],
    [{ found: 1234, setAside: null }, 'Dated collection deleted: 1,234 finds lost.'],
  ])('tells the deletion without known finds or without a file (%#)', async (deleted, text) => {
    vi.spyOn(api, 'deleteDatedCollection').mockResolvedValue(deleted)
    const w = await open(dated('inProgress'))
    await w.get('button.delete').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    // without a path too, the message stays until the user closes it
    expect(store.toasts.map((t) => [t.text, t.closable])).toEqual([[text, true]])
  })

  it.each([
    ['en', 0, 'Dated collection deleted: 0 finds lost.'],
    ['en', 1, 'Dated collection deleted: 1 find lost.'],
    ['fr', 0, 'Collection datée supprimée : 0 trouvaille perdue.'],
    ['fr', 1, 'Collection datée supprimée : 1 trouvaille perdue.'],
    ['fr', 1234, 'Collection datée supprimée : 1\u202f234 trouvailles perdues.'],
  ] as const)('agrees the number of finds lost in %s: %i', async (language, found, text) => {
    store.status!.language = language
    vi.spyOn(api, 'deleteDatedCollection').mockResolvedValue({ found, setAside: null })
    const w = await open(dated('inProgress'))
    await w.get('button.delete').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(store.toasts.map((t) => t.text)).toEqual([text])
  })

  it('shows the message of the backend on a refusal', async () => {
    vi.spyOn(api, 'deleteDatedCollection').mockRejectedValue(
      new ApiError(500, 'IO_ERROR', 'The dated collection could not be set aside. Nothing was changed.'),
    )
    const w = await open(dated('inProgress'))
    await w.get('button.delete').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(w.get('p.error-text').text()).toBe('The dated collection could not be set aside. Nothing was changed.')
    expect(store.toasts).toEqual([])
  })

  it('follows the language of the interface', async () => {
    store.status!.language = 'fr'
    vi.spyOn(api, 'deleteDatedCollection').mockResolvedValue({ found: 4, setAside: SET_ASIDE })
    const w = await open(dated('unreadable'))
    await w.get('button.delete').trigger('click')
    const d = dialog.current!
    expect([d.title, d.message, d.okLabel]).toEqual([
      'Supprimer la collection datée de Reign of the Warlock, Softcore ?',
      'Elle est illisible. Son fichier est mis de côté dans le dossier de données, puis supprimé. ' +
        'Ses trouvailles et leurs dates seront perdues. La collection globale et les trophées ne changent pas.',
      'Supprimer',
    ])
    d.resolve('ok')
    await flushPromises()
    expect(store.toasts.map((t) => t.text)).toEqual([
      `Collection datée supprimée : 4 trouvailles perdues. Son fichier a été mis de côté dans ${SET_ASIDE}.`,
    ])
  })

  it('asks for the confirmation of a readable one in French', async () => {
    store.status!.language = 'fr'
    const w = await open(dated('paused'))
    await w.get('button.delete').trigger('click')
    expect(dialog.current!.message).toBe(
      'Ses trouvailles et leurs dates seront perdues. Son fichier est mis de côté dans le dossier de données. ' +
        'La collection globale et les trophées ne changent pas.',
    )
  })
})
