import { enableAutoUnmount, flushPromises, mount, type DOMWrapper, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CharacterInfo,
  type ItemRecord,
  type MovePreview,
  type Status,
  type StashInfo,
} from '../api'
import { dialog } from '../dialogs'
import { clearPicks, isPicked, togglePick } from '../selection'
import { store } from '../store'
import MoveView from './MoveView.vue'

/** objet d'Azula : son id d'API, son nom, son empreinte, à l'emplacement `location` */
const rec = (n: number, name: string, location: string, x = 0, y = 0) =>
  ({
    id: `/Azula#${n}`,
    item: { name, code: 'hax', category: 'weap', quality: 'unique', invWidth: 1, invHeight: 1 },
    contentHash: `hash-${n}`,
    ownerType: 'character',
    ownerId: '/Azula',
    ownerName: 'Azula',
    folder: '',
    location,
    x,
    y,
  }) as ItemRecord

const SHAKO = rec(1, 'Shako', 'inventory', 0, 0)
const RING = rec(2, 'Ring', 'stash', 4, 4)

const CHARACTERS = [
  { id: '/Azula', name: 'Azula', folder: '', archived: false, expansion: true, hasMercenary: false },
] as CharacterInfo[]
const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash', folder: '', archived: false, normalTabs: 2 }] as StashInfo[]

/** aperçu accepté, sans avertissement */
const preview = (over: Partial<MovePreview> = {}): MovePreview => ({
  location: 'stash-tab-1',
  locationLabel: 'Tab 1',
  x: 4,
  y: 2,
  contentHash: 'hash-1',
  warnings: [],
  ...over,
})

let characters: ReturnType<typeof vi.spyOn>
let stashes: ReturnType<typeof vi.spyOn>
let characterSheet: ReturnType<typeof vi.spyOn>
let stashItems: ReturnType<typeof vi.spyOn>
let previewMove: ReturnType<typeof vi.spyOn>
let moveItem: ReturnType<typeof vi.spyOn>

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  store.toasts.splice(0)
  dialog.current = null
  clearPicks()
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
  characters = vi.spyOn(api, 'characters').mockResolvedValue(CHARACTERS)
  stashes = vi.spyOn(api, 'stashes').mockResolvedValue(STASHES)
  characterSheet = vi
    .spyOn(api, 'character')
    .mockResolvedValue({ character: CHARACTERS[0], items: [SHAKO, RING], hiddenCells: [] })
  stashItems = vi.spyOn(api, 'stash').mockResolvedValue([])
  previewMove = vi.spyOn(api, 'previewItemMove').mockResolvedValue(preview())
  moveItem = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
})

/** onglet Transfert : Azula à gauche, le coffre partagé à droite */
async function open() {
  const w = mount(MoveView)
  await flushPromises()
  const [left, right] = w.findAll('.owner-panel')
  await left.get('select.owner').setValue('/Azula')
  await right.get('select.owner').setValue('/Shared.d2i')
  await flushPromises()
  return w
}

const panels = (w: VueWrapper) => w.findAll('.owner-panel')
/** tuile d'un objet d'Azula, par son nom */
const tile = (w: VueWrapper, name: string) => panels(w)[0].findAll('.tile').find((b) => b.attributes('title') === name)!
/** case (x, y) de l'onglet `tab` du coffre partagé, à droite */
const stashCell = (w: VueWrapper, tab: number, x: number, y: number) =>
  panels(w)[1].findAll('section.panel')[tab - 1].findAll('.drop-cell')[y * 10 + x]

/** glisse l'objet sur la cible (case ou emplacement) et attend l'aperçu et le déplacement */
async function dragTo(from: DOMWrapper<Element>, to: DOMWrapper<Element>) {
  await from.trigger('dragstart', { dataTransfer: new DataTransfer() })
  await to.trigger('drop')
  await flushPromises()
}

describe('onglet Transfert : propriétaires', () => {
  it('montre deux panneaux côte à côte, chacun avec la liste des personnages et des coffres', async () => {
    const w = mount(MoveView)
    await flushPromises()
    expect(panels(w)).toHaveLength(2)
    for (const p of panels(w))
      expect(p.findAll('select.owner option').map((o) => o.text())).toEqual([
        'Choose a character or a shared stash…',
        'Azula',
        'Shared stash',
      ])
    expect(w.find('.load-error').exists()).toBe(false)
  })

  it("explique en haut de l'onglet comment déplacer et choisir un objet", async () => {
    const w = mount(MoveView)
    await flushPromises()
    expect(w.get('.help').text()).toBe(
      'Drag an item onto a cell or a slot to move it; click an item to pick it for “Move to…”.',
    )
    store.status = { language: 'fr' } as Status
    await flushPromises()
    expect(w.get('.help').text()).toBe(
      'Glissez un objet sur une case ou un emplacement pour le déplacer ; ' +
        'cliquez sur un objet pour le choisir pour « Déplacer vers… ».',
    )
  })

  it('montre chaque propriétaire choisi dans son panneau', async () => {
    const w = await open()
    expect(panels(w)[0].findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Shako', 'Ring'])
    expect(panels(w)[1].findAll('.panel-title').map((t) => t.text())).toEqual(['Tab 1 (0)', 'Tab 2 (0)'])
  })

  it('dit pourquoi les propriétaires ne se lisent pas, puis les relit quand les sauvegardes changent', async () => {
    characters.mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    const w = mount(MoveView)
    await flushPromises()
    const error = w.get('.load-error')
    expect(error.text()).toBe('The backend is not responding')
    expect(error.classes()).toContain('error-text')
    expect(panels(w)[0].findAll('select.owner option')).toHaveLength(1)
    store.revision++
    await flushPromises()
    expect(w.find('.load-error').exists()).toBe(false)
    expect(panels(w)[0].findAll('select.owner option')).toHaveLength(3)
    expect(stashes).toHaveBeenCalledTimes(2)
  })
})

describe('onglet Transfert : sélection', () => {
  it('montre la barre de la sélection, avec « Move to… », dès qu’un objet est choisi', async () => {
    const w = await open()
    expect(w.find('.move-selection').exists()).toBe(false)
    await tile(w, 'Shako').trigger('click')
    expect(w.get('.move-selection').text()).toContain('1 item selected')
    expect(w.get('.move-selection').findAll('button').map((b) => b.text())).toEqual(['Unselect all', 'Move to…'])
  })
})

describe('onglet Transfert : glisser-déposer', () => {
  it("vérifie le dépôt par l'aperçu, puis déplace l'objet avec son empreinte vers la case choisie", async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    const dest = { owner: '/Shared.d2i', place: 'stash-tab-1', cell: { x: 4, y: 2 } }
    expect(previewMove).toHaveBeenCalledWith('/Azula#1', dest)
    expect(moveItem).toHaveBeenCalledWith('/Azula#1', 'hash-1', dest)
    expect(previewMove.mock.invocationCallOrder[0]).toBeLessThan(moveItem.mock.invocationCallOrder[0])
  })

  it('après le déplacement, relit les deux panneaux, rafraîchit les vues et le confirme', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(store.revision).toBe(1)
    expect(characterSheet).toHaveBeenCalledTimes(2)
    expect(stashItems).toHaveBeenCalledTimes(2)
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Shako moved to Shared stash']])
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it("déplace aussi à l'intérieur d'un panneau, vers un emplacement d'équipement", async () => {
    const w = await open()
    await dragTo(tile(w, 'Ring'), panels(w)[0].findAll('.slot')[1])
    const dest = { owner: '/Azula', place: 'equipped', slot: 1 }
    expect(moveItem).toHaveBeenCalledWith('/Azula#2', 'hash-2', dest)
    expect(store.toasts.map((t) => t.text)).toEqual(['Ring moved to Azula'])
  })

  it("retire l'objet déplacé de la sélection", async () => {
    togglePick(SHAKO)
    togglePick(RING)
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 2, 0, 0))
    expect(isPicked('/Azula#1')).toBe(false)
    expect(isPicked('/Azula#2')).toBe(true)
  })

  it("ne déplace pas un objet dont l'aperçu a des avertissements, et les montre en nommant l'objet", async () => {
    previewMove.mockResolvedValue(
      preview({
        warnings: [
          { kind: 'level', message: 'Requires level 60 (is 42)', required: 60, actual: 42 },
          { kind: 'strength', message: 'Requires 50 strength (has 30)', required: 50, actual: 30 },
        ],
      }),
    )
    const w = await open()
    await dragTo(tile(w, 'Shako'), panels(w)[0].findAll('.slot')[1])
    expect(moveItem).not.toHaveBeenCalled()
    expect(store.revision).toBe(0)
    const result = w.get('.drop-result')
    expect(result.get('.not-moved').text()).toBe('Shako not moved:')
    expect(result.findAll('.warnings li').map((li) => li.text())).toEqual([
      'Requires level 60 (is 42)',
      'Requires 50 strength (has 30)',
    ])
  })

  it("le dit en français", async () => {
    store.status = { language: 'fr' } as Status
    previewMove.mockResolvedValue(
      preview({ warnings: [{ kind: 'class', message: 'Réservé au Paladin', required: 3, actual: 1 }] }),
    )
    const w = await open()
    await dragTo(tile(w, 'Shako'), panels(w)[0].findAll('.slot')[1])
    expect(w.get('.drop-result .not-moved').text()).toBe('Objet non déplacé : Shako')
  })

  it("ne déplace pas un objet refusé par l'aperçu, et donne la raison en nommant l'objet", async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 9, 9))
    expect(moveItem).not.toHaveBeenCalled()
    const refused = w.get('.drop-result .refused')
    expect(refused.text()).toBe('Shako: No room for this item')
    expect(refused.classes()).toContain('error-text')
  })

  it("montre le refus du déplacement lui-même, sans rien rafraîchir", async () => {
    moveItem.mockRejectedValue(new ApiError(409, 'ITEM_CHANGED', 'The item changed'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(w.get('.drop-result .refused').text()).toBe('Shako: The item changed')
    expect(store.revision).toBe(0)
    expect(store.toasts).toEqual([])
  })

  it('efface le message du dépôt précédent au dépôt suivant', async () => {
    previewMove.mockRejectedValueOnce(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 9, 9))
    expect(w.find('.drop-result').exists()).toBe(true)
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it("avertit par une fenêtre que le jeu tourne, à l'aperçu, sans rien déplacer ni proposer de forcer", async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(dialog.current!.message).toBe(
      'Quit the game before moving items: the move cannot be forced while the game is running.',
    )
    expect(moveItem).not.toHaveBeenCalled()
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('avertit de même quand le jeu a démarré entre l’aperçu et le déplacement', async () => {
    moveItem.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(store.revision).toBe(0)
  })

  it("ignore un dépôt qui ne vient pas d'un objet saisi, ou après un glisser abandonné", async () => {
    const w = await open()
    await stashCell(w, 1, 4, 2).trigger('drop')
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await tile(w, 'Shako').trigger('dragend')
    await stashCell(w, 1, 4, 2).trigger('drop')
    await flushPromises()
    expect(previewMove).not.toHaveBeenCalled()
  })

  it('laisse passer le dépôt sous les objets pendant un glisser, et seulement pendant', async () => {
    const w = await open()
    const root = () => w.get('.move-view')
    expect(root().classes()).not.toContain('dragging')
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(root().classes()).toContain('dragging')
    await stashCell(w, 1, 4, 2).trigger('drop')
    expect(root().classes()).not.toContain('dragging')
  })
})
