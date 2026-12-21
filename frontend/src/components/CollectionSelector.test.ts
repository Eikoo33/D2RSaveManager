import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type CollectionView, type DatedCollections, type Status } from '../api'
import { collection } from '../collection'
import { dialog } from '../dialogs'
import { formatDate } from '../i18n'
import { store } from '../store'
import CollectionSelector from './CollectionSelector.vue'

const STARTED = Date.UTC(2026, 11, 1, 10)
const TROPHY = { startedAt: Date.UTC(2026, 0, 1, 8), endedAt: Date.UTC(2026, 0, 4, 13, 30), found: 688 }

/** collection datée et trophées du mode affiché : par défaut, réglage actif, aucune collection datée ni trophée */
const overview = (over: Partial<DatedCollections> = {}): DatedCollections => ({
  enabled: true,
  total: 688,
  dated: { state: 'none', startedAt: null, endedAt: null, found: 0 },
  trophies: [],
  trophiesReadable: true,
  ...over,
})

/** collection datée dans l'état donné, et éventuellement des trophées */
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

/** sélecteur monté sur la collection datée lue `d` */
async function open(d: DatedCollections | null) {
  collection.dated = d
  const w = mount(CollectionSelector, { attachTo: document.body })
  await flushPromises()
  return w
}

type Wrapper = Awaited<ReturnType<typeof open>>
const options = (w: Wrapper) => w.findAll('select option').map((o) => [o.attributes('value'), o.text()])
const buttons = (w: Wrapper) => w.findAll('button').map((b) => b.text())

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
  vi.spyOn(api, 'status').mockResolvedValue(store.status)
  // relue après un refus : la même collection datée, la collection globale sans nouveauté
  vi.spyOn(api, 'datedCollections').mockImplementation(async () => collection.dated!)
  vi.spyOn(api, 'collection').mockResolvedValue({ novelties: 0 } as CollectionView)
})

describe('CollectionSelector : sélecteur', () => {
  it('propose la collection globale, la collection datée depuis son début, puis chaque trophée', async () => {
    const w = await open(dated('inProgress'))
    expect(w.get('label span').text()).toBe('Collection shown')
    expect(options(w)).toEqual([
      ['global', 'Global collection'],
      ['dated', `Dated collection, since ${formatDate(STARTED)}`],
      [
        `trophy:${TROPHY.startedAt}`,
        `Trophy: ${formatDate(TROPHY.startedAt)} to ${formatDate(TROPHY.endedAt)} (3 d 5 h)`,
      ],
    ])
    expect((w.get('select').element as HTMLSelectElement).value).toBe('global')
  })

  it('marque la collection datée en pause ou complète', async () => {
    let w = await open(dated('paused', []))
    expect(options(w)[1][1]).toBe(`Dated collection, since ${formatDate(STARTED)} (paused)`)
    w.unmount()
    w = await open(dated('complete', []))
    expect(options(w)[1][1]).toBe(`Dated collection, since ${formatDate(STARTED)} (complete)`)
  })

  it('en français', async () => {
    store.status!.language = 'fr'
    const w = await open(dated('paused'))
    expect(w.get('label span').text()).toBe('Collection affichée')
    expect(options(w).map(([, label]) => label)).toEqual([
      'Collection globale',
      `Collection datée, depuis le ${formatDate(STARTED)} (en pause)`,
      `Trophée : du ${formatDate(TROPHY.startedAt)} au ${formatDate(TROPHY.endedAt)} (3 j 5 h)`,
    ])
  })

  it('une collection datée illisible ne se propose pas ; les trophées restent', async () => {
    const w = await open(dated('unreadable'))
    expect(options(w).map(([value]) => value)).toEqual(['global', `trophy:${TROPHY.startedAt}`])
  })

  it('sans collection datée ni trophée à montrer, pas de sélecteur', async () => {
    let w = await open(overview())
    expect(w.find('select').exists()).toBe(false)
    w.unmount()
    w = await open(dated('unreadable', []))
    expect(w.find('select').exists()).toBe(false)
  })

  it('montre la collection choisie', async () => {
    vi.spyOn(api, 'datedCollections').mockResolvedValue(dated('inProgress'))
    const read = vi.spyOn(api, 'collection').mockResolvedValue({ novelties: 0 } as CollectionView)
    const w = await open(dated('inProgress'))
    await w.get('select').setValue(`trophy:${TROPHY.startedAt}`)
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith({ which: 'trophy', started: TROPHY.startedAt })
    expect((w.get('select').element as HTMLSelectElement).value).toBe(`trophy:${TROPHY.startedAt}`)
    await w.get('select').setValue('dated')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith({ which: 'dated' })
    await w.get('select').setValue('global')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith({ which: 'global' })
  })
})

describe('CollectionSelector : états', () => {
  it.each([
    [null],
    [overview({ enabled: false })],
  ])('réglage coupé ou collection datée pas lue (%#) : rien ne se montre', async (d) => {
    const w = await open(d)
    expect(w.html()).toBe('<!--v-if-->')
  })

  it('en cours : ni message ni bouton de début', async () => {
    collection.choice = { which: 'dated' }
    const w = await open(dated('inProgress'))
    expect(w.findAll('p')).toHaveLength(0)
    expect(buttons(w)).toEqual(['Delete the dated collection'])
  })

  it('complète : dit qu’elle devient un trophée au prochain scan, sans bouton', async () => {
    collection.choice = { which: 'dated' }
    const w = await open(dated('complete'))
    expect(w.get('p.state').text()).toBe('The dated collection is complete. It becomes a trophy at the next scan.')
    expect(buttons(w)).toEqual([])
  })

  it('en pause : dit qu’elle reprend au prochain scan qui lit toutes les sauvegardes', async () => {
    collection.choice = { which: 'dated' }
    const w = await open(dated('paused'))
    expect(w.get('p.state').text()).toBe(
      'The dated collection is paused. It resumes at the next scan that reads every save. ' +
        'What was found during the pause does not count.',
    )
    expect(buttons(w)).toEqual(['Delete the dated collection'])
  })

  it('illisible : le dit comme une erreur, avec le bouton de suppression', async () => {
    const w = await open(dated('unreadable'))
    expect(w.get('p.error-text').text()).toBe('The dated collection cannot be read. It can only be deleted.')
    expect(buttons(w)).toEqual(['Delete the dated collection'])
  })

  it('la liste montre la collection globale ou un trophée : pas de bouton de suppression', async () => {
    for (const state of ['inProgress', 'paused'] as const) {
      for (const choice of [{ which: 'global' }, { which: 'trophy', started: TROPHY.startedAt }] as const) {
        collection.choice = choice
        const w = await open(dated(state))
        expect(buttons(w)).toEqual([])
        w.unmount()
      }
    }
  })

  it('trophées illisibles : le dit comme une erreur', async () => {
    const w = await open(overview({ trophiesReadable: false }))
    expect(w.get('p.error-text').text()).toBe('The trophies cannot be read.')
  })

  it('en français', async () => {
    store.status!.language = 'fr'
    let w = await open(dated('complete'))
    expect(w.get('p.state').text()).toBe(
      'La collection datée est complète. Elle devient un trophée au prochain scan.',
    )
    w.unmount()
    collection.choice = { which: 'dated' }
    w = await open(dated('paused', []))
    expect(w.get('p.state').text()).toBe(
      'La collection datée est en pause. Elle reprend au prochain scan qui lit toutes les sauvegardes. ' +
        'Ce qui a été trouvé pendant la pause ne compte pas.',
    )
    expect(buttons(w)).toEqual(['Supprimer la collection datée'])
    w.unmount()
    w = await open(overview({ dated: dated('unreadable').dated, trophiesReadable: false }))
    expect(w.findAll('p.error-text').map((p) => p.text())).toEqual([
      'La collection datée est illisible. Elle peut seulement être supprimée.',
      'Les trophées sont illisibles.',
    ])
    w.unmount()
    w = await open(overview())
    expect(buttons(w)).toEqual(['Nouvelle collection datée'])
  })
})

describe('CollectionSelector : nouvelle collection datée', () => {
  it('sans collection datée, un bouton texte encadré la propose', async () => {
    const w = await open(overview())
    const button = w.get('button.start')
    expect(button.text()).toBe('New dated collection')
    expect(button.classes()).toEqual(['start', 'small'])
  })

  it('demande une confirmation qui dit ce qu’est une collection datée ; refusée, rien ne commence', async () => {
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

  it('confirmée, la commence et la choisit ; les boutons attendent la réponse', async () => {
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

  it('un refus montre le message du backend, effacé par l’essai suivant', async () => {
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

  it('un refus relit la collection datée ; réglage coupé ailleurs, plus rien ne se montre', async () => {
    vi.spyOn(api, 'startDatedCollection').mockRejectedValue(
      new ApiError(409, 'DATED_COLLECTIONS_TURNED_OFF', 'The dated collections are turned off.'),
    )
    vi.mocked(api.datedCollections).mockResolvedValue(overview({ enabled: false }))
    const w = await open(overview())
    await w.get('button.start').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(api.datedCollections).toHaveBeenCalledOnce()
    expect(w.html()).toBe('<!--v-if-->')
  })

  it('le message d’un refus disparaît quand le mode affiché change', async () => {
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

  it('en français', async () => {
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

describe('CollectionSelector : suppression de la collection datée', () => {
  const SET_ASIDE = 'C:\\data\\set-aside\\20261221\\dated-collection-ROTW-101500.json'

  // le bouton ne se propose que sur la collection datée montrée
  beforeEach(() => (collection.choice = { which: 'dated' }))

  it('un bouton danger, encadré', async () => {
    const w = await open(dated('inProgress'))
    expect(w.get('button.delete').classes()).toEqual(['delete', 'danger', 'small'])
  })

  it('confirmation de danger : nomme le mode, dit que les trouvailles et leurs dates sont perdues', async () => {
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

  it('illisible : la confirmation dit qu’elle ne se lit pas et que son fichier est mis de côté', async () => {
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

  it('confirmée, la supprime, dit les trouvailles perdues et où le fichier est mis de côté', async () => {
    const remove = vi.spyOn(api, 'deleteDatedCollection').mockResolvedValue({ found: 4, setAside: SET_ASIDE })
    const w = await open(dated('inProgress'))
    await w.get('button.delete').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(remove).toHaveBeenCalledOnce()
    expect(collection.choice).toEqual({ which: 'global' })
    expect(store.revision).toBe(1)
    // il donne un chemin complet : il reste jusqu'à ce que l'utilisateur le ferme
    expect(store.toasts.map((t) => [t.kind, t.text, t.closable])).toEqual([
      ['ok', `Dated collection deleted: 4 finds lost. Its file was set aside in ${SET_ASIDE}.`, true],
    ])
  })

  it.each([
    [{ found: null, setAside: SET_ASIDE }, `Dated collection deleted. Its file was set aside in ${SET_ASIDE}.`],
    [{ found: 1234, setAside: null }, 'Dated collection deleted: 1,234 finds lost.'],
  ])('sans trouvailles connues ou sans fichier (%#)', async (deleted, text) => {
    vi.spyOn(api, 'deleteDatedCollection').mockResolvedValue(deleted)
    const w = await open(dated('inProgress'))
    await w.get('button.delete').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    // sans chemin aussi, le message reste jusqu'à ce que l'utilisateur le ferme
    expect(store.toasts.map((t) => [t.text, t.closable])).toEqual([[text, true]])
  })

  it.each([
    ['en', 0, 'Dated collection deleted: 0 finds lost.'],
    ['en', 1, 'Dated collection deleted: 1 find lost.'],
    ['fr', 0, 'Collection datée supprimée : 0 trouvaille perdue.'],
    ['fr', 1, 'Collection datée supprimée : 1 trouvaille perdue.'],
    ['fr', 1234, 'Collection datée supprimée : 1\u202f234 trouvailles perdues.'],
  ] as const)('accorde le nombre de trouvailles perdues en %s : %i', async (language, found, text) => {
    store.status!.language = language
    vi.spyOn(api, 'deleteDatedCollection').mockResolvedValue({ found, setAside: null })
    const w = await open(dated('inProgress'))
    await w.get('button.delete').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(store.toasts.map((t) => t.text)).toEqual([text])
  })

  it('un refus montre le message du backend', async () => {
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

  it('en français', async () => {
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

  it('en français, la confirmation d’une collection lisible', async () => {
    store.status!.language = 'fr'
    const w = await open(dated('paused'))
    await w.get('button.delete').trigger('click')
    expect(dialog.current!.message).toBe(
      'Ses trouvailles et leurs dates seront perdues. Son fichier est mis de côté dans le dossier de données. ' +
        'La collection globale et les trophées ne changent pas.',
    )
  })
})
