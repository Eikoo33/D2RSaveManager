import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CollectionGroup,
  type CollectionStart as Start,
  type CollectionView as View,
  type GameKind,
  type Status,
} from '../api'
import { collection } from '../collection'
import { dialog } from '../dialogs'
import { store } from '../store'
import CollectionStart from './CollectionStart.vue'

/** catégorie du mur, sans sous-groupe ni entrée */
const category = (key: string, label: string, total: number): CollectionGroup => ({
  key,
  label,
  found: 0,
  total,
  groups: [],
  entries: [],
})

/** collection pas commencée du mode donné */
function view(gameKind: GameKind = 'rotw', hardcore = false, state: View['state'] = 'notStarted'): View {
  return {
    gameMode: { gameKind, hardcore },
    state,
    startedAt: null,
    found: 0,
    total: 688,
    novelties: 0,
    originLabels: { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' },
    categories: [
      category('uniques', 'Uniques', 421),
      category('setItems', 'Set items', 159),
      category('runes', 'Runes', 33),
      category('runewords', 'Runewords', 75),
    ],
    lastFinds: [],
    progress: [],
  }
}

const start = (v: View = view()) => mount(CollectionStart, { props: { view: v } })
type W = ReturnType<typeof start>

const button = (w: W, choice: 'new' | 'takeOver') => w.get<HTMLButtonElement>(`button.${choice}`)
/** explication liée au bouton par aria-describedby */
const hint = (w: W, choice: 'new' | 'takeOver') =>
  w.get(`[id="${button(w, choice).attributes('aria-describedby')}"]`).text()

/** attend la boîte de confirmation et y répond */
async function answer(ok: boolean) {
  await vi.waitFor(() => expect(dialog.current).not.toBeNull())
  const d = dialog.current!
  d.resolve(ok ? '' : null)
  await flushPromises()
  return d
}

const toasts = () => store.toasts.map((t) => [t.kind, t.text])

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en', collectionNovelties: 0, gameMode: { gameKind: 'rotw', hardcore: false } } as Status
  store.toasts.splice(0)
  dialog.current = null
  collection.view = null
  collection.error = null
})

describe('CollectionStart', () => {
  it('dit que la collection n’est pas commencée, ce qu’il y a à trouver, puis les deux choix', () => {
    const w = start()
    expect(w.get('.state').text()).toBe('The collection of this game mode is not started.')
    expect(w.findAll('.to-find li').map((li) => li.text())).toEqual([
      'Uniques: 421 to find',
      'Set items: 159 to find',
      'Runes: 33 to find',
      'Runewords: 75 to find',
    ])
    expect(w.get('.question').text()).toBe('How do you want to start it?')
    expect(button(w, 'new').text()).toBe('New collection')
    expect(button(w, 'takeOver').text()).toBe('Take over what exists')
    for (const b of w.findAll('button')) {
      expect(b.classes()).not.toContain('ghost')
      expect(b.attributes('disabled')).toBeUndefined()
    }
    expect(hint(w, 'new')).toBe('Starts with nothing found: only what the scans see from now on is recorded.')
    expect(w.find('.progress').exists()).toBe(false)
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('Reign of the Warlock : la reprise lit la Chronique, puis les sauvegardes', () => {
    expect(hint(start(view('rotw')), 'takeOver')).toBe(
      "Reads the game's Chronicle (the date and source of the uniques, set items and runewords it recorded), then " +
        'your characters, archives and shared stash: what only they hold is marked found before, dated today.',
    )
  })

  it('Expansion : la reprise ne lit que les sauvegardes, faute de Chronique', () => {
    expect(hint(start(view('expansion')), 'takeOver')).toBe(
      'Reads your characters, archives and shared stash: everything they hold is marked found before, dated today. ' +
        'The Expansion has no Chronicle.',
    )
  })

  it('les deux explications sont distinctes et chacune liée à son bouton', () => {
    const w = start()
    const ids = [button(w, 'new'), button(w, 'takeOver')].map((b) => b.attributes('aria-describedby'))
    expect(ids[0]).toBeTruthy()
    expect(ids[1]).toBeTruthy()
    expect(ids[0]).not.toBe(ids[1])
  })

  it("en français, dans la langue de l'interface", () => {
    store.status!.language = 'fr'
    const w = start(view('expansion'))
    expect(w.get('.state').text()).toBe("La collection de ce mode de jeu n'est pas commencée.")
    expect(w.get('.to-find li').text()).toBe('Uniques : 421 à trouver')
    expect(w.get('.question').text()).toBe('Comment voulez-vous la commencer ?')
    expect(button(w, 'new').text()).toBe('Nouvelle collection')
    expect(button(w, 'takeOver').text()).toBe("Reprendre l'existant")
    expect(hint(w, 'new')).toBe(
      'Commence sans rien de trouvé : seul ce que les scans verront désormais est enregistré.',
    )
    expect(hint(w, 'takeOver')).toBe(
      "Lit vos personnages, vos archives et le coffre partagé : tout ce qu'ils contiennent est marqué trouvé avant, " +
        "daté d'aujourd'hui. L'Expansion n'a pas de Chronique.",
    )
    expect(hint(start(view('rotw')), 'takeOver')).toBe(
      "Lit la Chronique du jeu (la date et la source des uniques, objets de set et mots runiques qu'elle a notés), " +
        "puis vos personnages, vos archives et le coffre partagé : ce qu'eux seuls contiennent est marqué trouvé " +
        "avant, daté d'aujourd'hui.",
    )
  })

  it('nouvelle collection : demande confirmation avec son propre texte ; refusée, rien ne démarre', async () => {
    const startSpy = vi.spyOn(api, 'startCollection')
    const w = start(view('rotw', true))
    await button(w, 'new').trigger('click')
    const d = await answer(false)
    expect([d.kind, d.title, d.message, d.okLabel, d.danger]).toEqual([
      'confirm',
      'Start the collection',
      'The collection of this game mode (Reign of the Warlock, Hardcore) will start with nothing found. ' +
        'A started collection cannot be reset.',
      'New collection',
      false,
    ])
    expect(startSpy).not.toHaveBeenCalled()
    expect(button(w, 'new').attributes('disabled')).toBeUndefined()
    expect(w.find('.progress').exists()).toBe(false)
  })

  it('reprise : demande confirmation avec son propre texte', async () => {
    store.status!.language = 'fr'
    const startSpy = vi.spyOn(api, 'startCollection')
    const w = start(view('expansion', false))
    await button(w, 'takeOver').trigger('click')
    const d = await answer(false)
    expect([d.title, d.message, d.okLabel]).toEqual([
      'Commencer la collection',
      'La collection de ce mode de jeu (Expansion, Softcore) commencera avec ce que vos sauvegardes contiennent ' +
        'déjà. Une collection commencée ne peut pas être remise à zéro.',
      "Reprendre l'existant",
    ])
    expect(startSpy).not.toHaveBeenCalled()
  })

  it('pendant le démarrage : les deux boutons désactivés et un texte de progression', async () => {
    let finish!: (s: Start) => void
    vi.spyOn(api, 'startCollection').mockReturnValue(new Promise((r) => (finish = r)))
    vi.spyOn(api, 'collection').mockResolvedValue(view('rotw', false, 'started'))
    const w = start()
    await button(w, 'takeOver').trigger('click')
    await answer(true)
    expect(api.startCollection).toHaveBeenCalledWith('takeOver')
    expect(button(w, 'new').attributes('disabled')).toBeDefined()
    expect(button(w, 'takeOver').attributes('disabled')).toBeDefined()
    expect(w.get('.progress').text()).toBe('Taking over what exists… This may take a moment.')
    expect(w.get('.progress').attributes('role')).toBe('status')
    finish({ fromChronicle: 0, foundBefore: 0 })
    await flushPromises()
    expect(w.find('.progress').exists()).toBe(false)
  })

  it('texte de progression de la nouvelle collection', async () => {
    vi.spyOn(api, 'startCollection').mockReturnValue(new Promise(() => {}))
    const w = start()
    await button(w, 'new').trigger('click')
    await answer(true)
    expect(api.startCollection).toHaveBeenCalledWith('new')
    expect(w.get('.progress').text()).toBe('Starting the collection…')
  })

  it('nouvelle collection démarrée : relit la collection, puis le dit dans un toast', async () => {
    vi.spyOn(api, 'startCollection').mockResolvedValue({ fromChronicle: 0, foundBefore: 0 })
    const started = view('rotw', false, 'started')
    vi.spyOn(api, 'collection').mockResolvedValue(started)
    const w = start()
    await button(w, 'new').trigger('click')
    await answer(true)
    expect(collection.view).toEqual(started)
    expect(toasts()).toEqual([['ok', 'Collection started: nothing found yet.']])
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('reprise en Reign of the Warlock : les trouvailles de la Chronique et celles trouvées avant', async () => {
    vi.spyOn(api, 'startCollection').mockResolvedValue({ fromChronicle: 1234, foundBefore: 56 })
    vi.spyOn(api, 'collection').mockResolvedValue(view('rotw', false, 'started'))
    const w = start(view('rotw'))
    await button(w, 'takeOver').trigger('click')
    await answer(true)
    expect(toasts()).toEqual([['ok', 'Collection taken over: 1,234 find(s) from the Chronicle, 56 found before.']])
  })

  it('reprise en Expansion : seulement celles trouvées avant ; en français', async () => {
    store.status!.language = 'fr'
    vi.spyOn(api, 'startCollection').mockResolvedValue({ fromChronicle: 0, foundBefore: 1234 })
    vi.spyOn(api, 'collection').mockResolvedValue(view('expansion', false, 'started'))
    const w = start(view('expansion'))
    await button(w, 'takeOver').trigger('click')
    await answer(true)
    expect(toasts()).toEqual([['ok', 'Collection reprise : 1\u202f234 trouvé(s) avant.']])
  })

  it('en français, les autres messages', async () => {
    store.status!.language = 'fr'
    vi.spyOn(api, 'startCollection').mockResolvedValue({ fromChronicle: 2, foundBefore: 3 })
    vi.spyOn(api, 'collection').mockResolvedValue(view('rotw', false, 'started'))
    const w = start(view('rotw'))
    await button(w, 'takeOver').trigger('click')
    await answer(true)
    await button(w, 'new').trigger('click')
    await answer(true)
    expect(toasts()).toEqual([
      ['ok', 'Collection reprise : 2 trouvaille(s) de la Chronique, 3 trouvé(s) avant.'],
      ['ok', "Collection commencée : rien de trouvé pour l'instant."],
    ])
  })

  it('textes de progression en français', async () => {
    store.status!.language = 'fr'
    vi.spyOn(api, 'startCollection').mockReturnValue(new Promise(() => {}))
    const w = start()
    await button(w, 'new').trigger('click')
    await answer(true)
    expect(w.get('.progress').text()).toBe('Démarrage de la collection…')
    const other = start()
    await button(other, 'takeOver').trigger('click')
    await answer(true)
    expect(other.get('.progress').text()).toBe("Reprise de l'existant… Cela peut prendre un moment.")
  })

  it("refus : le message de l'erreur, sans relire ; les boutons reviennent ; un nouvel essai l'efface", async () => {
    const read = vi.spyOn(api, 'collection')
    vi.spyOn(api, 'startCollection')
      .mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'The collection could not be written.'))
      .mockReturnValueOnce(new Promise(() => {}))
    const w = start()
    await button(w, 'new').trigger('click')
    await answer(true)
    expect(w.get('.error-text').text()).toBe('The collection could not be written.')
    expect(read).not.toHaveBeenCalled()
    expect(toasts()).toEqual([])
    expect(button(w, 'new').attributes('disabled')).toBeUndefined()
    expect(w.find('.progress').exists()).toBe(false)
    await button(w, 'takeOver').trigger('click')
    await answer(true)
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it("déjà commencée (par une autre fenêtre) : le message dans un toast d'erreur, puis la collection relue", async () => {
    vi.spyOn(api, 'startCollection').mockRejectedValue(
      new ApiError(409, 'COLLECTION_ALREADY_STARTED', 'The collection of this game mode is already started.'),
    )
    const started = view('rotw', false, 'started')
    const read = vi.spyOn(api, 'collection').mockResolvedValue(started)
    const w = start()
    await button(w, 'takeOver').trigger('click')
    await answer(true)
    expect(toasts()).toEqual([['error', 'The collection of this game mode is already started.']])
    expect(w.find('.error-text').exists()).toBe(false)
    expect(read).toHaveBeenCalledTimes(1)
    expect(collection.view).toEqual(started)
  })
})
