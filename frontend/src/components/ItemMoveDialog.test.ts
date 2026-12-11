import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CharacterInfo,
  type ItemRecord,
  type MoveDestination,
  type MovePreview,
  type Status,
  type StashInfo,
} from '../api'
import { dialog } from '../dialogs'
import { clearPicks, isPicked, togglePick } from '../selection'
import { store } from '../store'
import ItemMoveDialog from './ItemMoveDialog.vue'

/** objet choisi : son id d'API, son nom, son empreinte et son propriétaire (Azula, personnage actif, par défaut) */
const rec = (id: string, name: string, over: Partial<ItemRecord> = {}) =>
  ({
    id,
    item: { name },
    contentHash: `hash-${id}`,
    ownerType: 'character',
    ownerId: id.split('#')[0],
    ownerName: 'Azula',
    folder: '',
    location: 'inventory',
    x: 0,
    y: 0,
    ...over,
  }) as ItemRecord

const SHAKO = rec('/Azula#1', 'Shako')
const RING = rec('/Azula#2', 'Ring')
const AMULET = rec('/Azula#3', 'Amulet')

const CHARACTERS = [
  { id: '/Azula', name: 'Azula', folder: '', archived: false, expansion: true, hasMercenary: true },
  { id: 'Mules/Bob', name: 'Bob', folder: 'Mules', archived: true, expansion: false, hasMercenary: false },
] as CharacterInfo[]

const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash', folder: '', archived: false, normalTabs: 3 }] as StashInfo[]

/** aperçu accepté : première case libre de l'inventaire */
const preview = (over: Partial<MovePreview> = {}): MovePreview => ({
  location: 'inventory',
  locationLabel: 'Inventory',
  x: 0,
  y: 2,
  contentHash: 'h',
  warnings: [],
  ...over,
})

let previewMove: ReturnType<typeof vi.spyOn>
let characterSheet: ReturnType<typeof vi.spyOn>

/** fiche d'Azula relue par l'API : ces objets, avec leurs ids du moment */
const sheet = (...items: ItemRecord[]) =>
  ({ character: CHARACTERS[0], items, hiddenCells: [] }) as Awaited<ReturnType<typeof api.character>>

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  store.revision = 0
  dialog.current = null
  clearPicks()
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
  vi.spyOn(api, 'characters').mockResolvedValue(CHARACTERS)
  vi.spyOn(api, 'stashes').mockResolvedValue(STASHES)
  previewMove = vi.spyOn(api, 'previewItemMove').mockResolvedValue(preview())
  // par défaut, la fiche relue garde les ids d'origine
  characterSheet = vi.spyOn(api, 'character').mockResolvedValue(sheet(SHAKO, RING, AMULET))
})

async function open(items: ItemRecord[] = [SHAKO]) {
  const w = mount(ItemMoveDialog, { props: { items } })
  await flushPromises()
  return w
}

/** choisit le propriétaire puis la place, et attend les aperçus */
async function choose(w: VueWrapper, owner: string, place?: string) {
  await w.get('select.owner').setValue(owner)
  if (place !== undefined) await w.get('select.place').setValue(place)
  await flushPromises()
}

/** options d'une liste : valeur, texte, et libellé du groupe qui la contient ('' hors groupe) */
const options = (w: VueWrapper, select: string) =>
  [...w.get(select).element.querySelectorAll('option')].map((o) => [
    o.value,
    o.textContent!.trim(),
    o.parentElement instanceof HTMLOptGroupElement ? o.parentElement.label : '',
  ])

const moveButton = (w: VueWrapper) => w.get('button.primary')
const rows = (w: VueWrapper) => w.findAll('.previews > li')
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

describe('fenêtre de déplacement : destinations', () => {
  it("nomme l'objet à déplacer, ou le nombre d'objets", async () => {
    expect((await open()).get('h3').text()).toBe('Move Shako')
    expect((await open([SHAKO, RING])).get('h3').text()).toBe('Move 2 items')
  })

  it('propose les personnages puis les coffres partagés, le dossier des archivés entre parenthèses', async () => {
    const w = await open()
    expect(options(w, 'select.owner')).toEqual([
      ['', 'Choose a character or a shared stash…', ''],
      ['/Azula', 'Azula', 'Characters'],
      ['Mules/Bob', 'Bob (Mules)', 'Characters'],
      ['/Shared.d2i', 'Shared stash', 'Shared stashes'],
    ])
    expect(w.get('select.place').attributes('disabled')).toBeDefined()
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it('dit pourquoi les propriétaires ne peuvent pas être lus, et ne propose alors aucune destination', async () => {
    vi.spyOn(api, 'stashes').mockRejectedValue(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    const w = await open()
    const error = w.get('.load-error')
    expect(error.text()).toBe('The backend is not responding')
    expect(error.classes()).toContain('error-text')
    expect(options(w, 'select.owner')).toEqual([['', 'Choose a character or a shared stash…', '']])
  })

  it("n'affiche aucune erreur quand les propriétaires sont lus", async () => {
    expect((await open()).find('.load-error').exists()).toBe(false)
  })

  it("propose, pour un personnage, ses grilles, ses emplacements d'équipement et ceux de son mercenaire", async () => {
    const w = await open()
    await choose(w, '/Azula')
    expect(w.get('select.place').attributes('disabled')).toBeUndefined()
    expect(options(w, 'select.place')).toEqual([
      ['', 'Choose a place…', ''],
      ['inventory', 'Inventory', ''],
      ['stash', 'Personal stash', ''],
      ['cube', 'Horadric Cube', ''],
      ['equipped:1', 'Head', 'Equipment'],
      ['equipped:2', 'Amulet', 'Equipment'],
      ['equipped:3', 'Body armor', 'Equipment'],
      ['equipped:4', 'Right hand', 'Equipment'],
      ['equipped:5', 'Left hand', 'Equipment'],
      ['equipped:6', 'Right ring', 'Equipment'],
      ['equipped:7', 'Left ring', 'Equipment'],
      ['equipped:8', 'Belt', 'Equipment'],
      ['equipped:9', 'Boots', 'Equipment'],
      ['equipped:10', 'Gloves', 'Equipment'],
      ['equipped:11', 'Right hand (weapon set II)', 'Equipment'],
      ['equipped:12', 'Left hand (weapon set II)', 'Equipment'],
      ['mercenary:1', 'Head', 'Mercenary'],
      ['mercenary:3', 'Body armor', 'Mercenary'],
      ['mercenary:4', 'Right hand', 'Mercenary'],
      ['mercenary:5', 'Left hand', 'Mercenary'],
    ])
  })

  it("ne propose le second jeu d'armes qu'en extension, et le mercenaire qu'au personnage qui en a un", async () => {
    const w = await open()
    await choose(w, 'Mules/Bob')
    const values = options(w, 'select.place').map(([v]) => v)
    expect(values).not.toContain('equipped:11')
    expect(values).not.toContain('equipped:12')
    expect(values.some((v) => v.startsWith('mercenary'))).toBe(false)
    expect(values).toContain('equipped:10')
  })

  it('propose, pour un coffre partagé, ses onglets normaux', async () => {
    const w = await open()
    await choose(w, '/Shared.d2i')
    expect(options(w, 'select.place')).toEqual([
      ['', 'Choose a place…', ''],
      ['stash-tab-1', 'Tab 1', ''],
      ['stash-tab-2', 'Tab 2', ''],
      ['stash-tab-3', 'Tab 3', ''],
    ])
  })

  it("en français", async () => {
    store.status = { language: 'fr' } as Status
    const w = await open([SHAKO, RING])
    expect(w.get('h3').text()).toBe('Déplacer 2 objets')
    expect(options(w, 'select.owner')[0][1]).toBe('Choisir un personnage ou un coffre partagé…')
    expect(options(w, 'select.owner')[1][2]).toBe('Personnages')
    await choose(w, '/Azula')
    expect(options(w, 'select.place').slice(0, 2)).toEqual([
      ['', 'Choisir une place…', ''],
      ['inventory', 'Inventaire', ''],
    ])
    expect(options(w, 'select.place').find(([v]) => v === 'equipped:11')![1]).toBe('Main droite (arme II)')
    expect(moveButton(w).text()).toBe('Déplacer')
  })
})

describe('fenêtre de déplacement : aperçu', () => {
  it("demande l'aperçu de chaque objet pour la place choisie, et montre leur place d'arrivée", async () => {
    previewMove.mockResolvedValueOnce(preview()).mockResolvedValueOnce(preview({ x: 2, y: 0 }))
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')

    const destination: MoveDestination = { owner: '/Azula', place: 'inventory' }
    expect(previewMove.mock.calls).toEqual([
      ['/Azula#1', destination],
      ['/Azula#2', destination],
    ])
    expect(rows(w).map((r) => r.text())).toEqual([
      'Shako → Inventory, column 1, row 3',
      'Ring → Inventory, column 3, row 1',
    ])
    expect(moveButton(w).attributes('disabled')).toBeUndefined()
  })

  it("envoie le numéro d'emplacement, et ne montre que le libellé d'un objet équipé", async () => {
    previewMove.mockResolvedValue(preview({ location: 'mercenary', locationLabel: 'Mercenary — Head', x: 1 }))
    const w = await open()
    await choose(w, '/Azula', 'mercenary:1')
    expect(previewMove).toHaveBeenCalledWith('/Azula#1', { owner: '/Azula', place: 'mercenary', slot: 1 })
    expect(rows(w).map((r) => r.text())).toEqual(['Shako → Mercenary — Head'])
  })

  it("montre les avertissements, et le déplacement n'est alors pas disponible", async () => {
    previewMove.mockResolvedValue(
      preview({
        location: 'equipped',
        locationLabel: 'Equipped — Head',
        warnings: [
          { kind: 'class', message: 'Reserved to the Paladin', required: 3, actual: 1 },
          { kind: 'level', message: 'Requires level 60 (is 42)', required: 60, actual: 42 },
          { kind: 'strength', message: 'Requires 50 strength (has 30)', required: 50, actual: 30 },
          { kind: 'dexterity', message: 'Requires 40 dexterity (has 20)', required: 40, actual: 20 },
        ],
      }),
    )
    const w = await open()
    await choose(w, '/Azula', 'equipped:1')
    expect(w.findAll('.previews .warnings li').map((li) => li.text())).toEqual([
      'Reserved to the Paladin',
      'Requires level 60 (is 42)',
      'Requires 50 strength (has 30)',
      'Requires 40 dexterity (has 20)',
    ])
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it("nomme l'objet refusé et donne la raison du backend ; le déplacement n'est pas disponible", async () => {
    previewMove
      .mockResolvedValueOnce(preview())
      .mockRejectedValueOnce(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    const refused = w.get('.previews .refused')
    expect(refused.text()).toBe('Ring: No room for this item')
    expect(refused.classes()).toContain('error-text')
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it('nomme aussi l’objet refusé en français', async () => {
    store.status = { language: 'fr' } as Status
    previewMove.mockRejectedValue(new ApiError(409, 'EQUIP_REFUSED', 'Emplacement occupé'))
    const w = await open()
    await choose(w, '/Azula', 'equipped:1')
    expect(w.get('.previews .refused').text()).toBe('Shako : Emplacement occupé')
  })

  it("efface la place et l'aperçu quand le propriétaire change", async () => {
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    expect(rows(w)[0].text()).toContain('→')
    await choose(w, '/Shared.d2i')
    expect((w.get('select.place').element as HTMLSelectElement).value).toBe('')
    expect(rows(w).map((r) => r.text())).toEqual(['Shako'])
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })
})

describe('fenêtre de déplacement : jeu en cours', () => {
  it("avertit par une fenêtre qu'il faut quitter le jeu, sans proposer de forcer", async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    expect(dialog.current).toMatchObject({
      kind: 'alert',
      title: 'Diablo II: Resurrected is running',
      message: 'Quit the game before moving items: the move cannot be forced while the game is running.',
    })
    expect(w.find('.previews .refused').exists()).toBe(false)
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it('arrête aussi le déplacement lancé quand le jeu a démarré entre-temps', async () => {
    const move = vi.spyOn(api, 'moveItem').mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    togglePick(SHAKO)
    togglePick(RING)
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(move).toHaveBeenCalledOnce()
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(isPicked('/Azula#1')).toBe(true)
    expect(w.emitted('close')).toBeUndefined()
  })
})

describe('fenêtre de déplacement : déplacement', () => {
  it("déplace l'objet avec son empreinte, le retire de la sélection, rafraîchit la vue et se ferme", async () => {
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    togglePick(SHAKO)
    togglePick(AMULET)
    const w = await open([SHAKO])
    await choose(w, 'Mules/Bob', 'stash')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move).toHaveBeenCalledWith('/Azula#1', 'hash-/Azula#1', { owner: 'Mules/Bob', place: 'stash' })
    expect(isPicked('/Azula#1')).toBe(false)
    expect(isPicked('/Azula#3')).toBe(true)
    expect(store.revision).toBe(1)
    expect(toasts()).toEqual([['ok', 'Shako moved to Bob']])
    expect(w.emitted('close')).toHaveLength(1)
  })

  it("déplace plusieurs objets un par un, dans l'ordre, et l'annonce", async () => {
    const order: string[] = []
    vi.spyOn(api, 'moveItem').mockImplementation(async (id) => {
      order.push(id)
      return preview()
    })
    const w = await open([SHAKO, RING, AMULET])
    await choose(w, '/Shared.d2i', 'stash-tab-2')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(order).toEqual(['/Azula#1', '/Azula#2', '/Azula#3'])
    expect(toasts()).toEqual([['ok', '3 items moved to Shared stash']])
    expect(w.emitted('close')).toHaveLength(1)
  })

  it("attend la fin d'un déplacement avant de lancer le suivant", async () => {
    let finish!: () => void
    const move = vi.spyOn(api, 'moveItem').mockImplementationOnce(
      () => new Promise<MovePreview>((resolve) => (finish = () => resolve(preview()))),
    )
    move.mockResolvedValue(preview())
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(move).toHaveBeenCalledOnce()
    expect(moveButton(w).attributes('disabled')).toBeDefined()

    finish()
    await flushPromises()
    expect(move).toHaveBeenCalledTimes(2)
  })

  it("s'arrête au premier refus : ceux d'avant restent déplacés, les autres en place ; l'objet est nommé", async () => {
    const move = vi
      .spyOn(api, 'moveItem')
      .mockResolvedValueOnce(preview())
      .mockRejectedValueOnce(new ApiError(409, 'ITEM_CHANGED', 'The item changed since the preview'))
    togglePick(SHAKO)
    togglePick(RING)
    togglePick(AMULET)
    const w = await open([SHAKO, RING, AMULET])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls.map(([id]) => id)).toEqual(['/Azula#1', '/Azula#2'])
    expect(isPicked('/Azula#1')).toBe(false)
    expect(isPicked('/Azula#2')).toBe(true)
    expect(isPicked('/Azula#3')).toBe(true)
    const stopped = w.get('.stopped')
    expect(stopped.text()).toBe('Move stopped. Ring: The item changed since the preview')
    expect(stopped.classes()).toContain('error-text')
    expect(store.revision).toBe(1)
    expect(toasts()).toEqual([])
    expect(moveButton(w).attributes('disabled')).toBeDefined()
    expect(w.emitted('close')).toBeUndefined()
  })

  it("ne rafraîchit rien quand le premier objet est refusé", async () => {
    vi.spyOn(api, 'moveItem').mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(w.get('.stopped').text()).toBe('Move stopped. Shako: No room for this item')
    expect(store.revision).toBe(0)
  })

  it('annonce le déplacement en français', async () => {
    store.status = { language: 'fr' } as Status
    // le rafraîchissement après le premier déplacement relit l'état : la langue reste le français
    vi.spyOn(api, 'status').mockResolvedValue({ language: 'fr' } as Status)
    vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    const one = await open([SHAKO])
    await choose(one, '/Azula', 'inventory')
    await moveButton(one).trigger('click')
    await flushPromises()
    const several = await open([SHAKO, RING])
    await choose(several, '/Azula', 'inventory')
    await moveButton(several).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([
      ['ok', 'Objet déplacé vers Azula : Shako'],
      ['ok', '2 objets déplacés vers Azula'],
    ])
  })
})

describe('fenêtre de déplacement : série, objet retrouvé après chaque déplacement', () => {
  /** lance le déplacement vers le coffre personnel de Bob et rend l'espion de moveItem */
  async function run(items: ItemRecord[], destination: [string, string] = ['Mules/Bob', 'stash']) {
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    const w = await open(items)
    await choose(w, destination[0], destination[1])
    await moveButton(w).trigger('click')
    await flushPromises()
    return { w, move }
  }

  it("relit la fiche source avant l'objet suivant, et prend l'id actuel de l'objet de même empreinte", async () => {
    // après le départ de Shako, Ring devient le premier objet d'Azula
    characterSheet.mockResolvedValue(sheet(rec('/Azula#1', 'Ring', { contentHash: 'hash-/Azula#2' })))
    const { move } = await run([SHAKO, RING])

    const destination = { owner: 'Mules/Bob', place: 'stash' }
    expect(move.mock.calls).toEqual([
      ['/Azula#1', 'hash-/Azula#1', destination],
      ['/Azula#1', 'hash-/Azula#2', destination],
    ])
    expect(characterSheet).toHaveBeenCalledOnce()
    expect(characterSheet).toHaveBeenCalledWith('', 'Azula')
    expect(characterSheet.mock.invocationCallOrder[0]).toBeGreaterThan(move.mock.invocationCallOrder[0])
  })

  it("relit la fiche d'un personnage archivé dans son dossier", async () => {
    const own = (id: string, name: string, hash: string) =>
      rec(id, name, { ownerId: 'Mules/Bob', ownerName: 'Bob', folder: 'Mules', contentHash: hash })
    characterSheet.mockResolvedValue(sheet(own('Mules/Bob#1', 'Ring', 'r')))
    const { move } = await run([own('Mules/Bob#1', 'Shako', 's'), own('Mules/Bob#2', 'Ring', 'r')], [
      '/Azula',
      'inventory',
    ])
    expect(characterSheet).toHaveBeenCalledWith('Mules', 'Bob')
    expect(move.mock.calls.map(([id, hash]) => [id, hash])).toEqual([
      ['Mules/Bob#1', 's'],
      ['Mules/Bob#1', 'r'],
    ])
  })

  it("relit les objets d'un coffre partagé source", async () => {
    const own = (id: string, name: string, hash: string) =>
      rec(id, name, { ownerType: 'stash', ownerId: '/Shared.d2i', ownerName: 'Shared stash', contentHash: hash })
    const stash = vi.spyOn(api, 'stash').mockResolvedValue([own('/Shared.d2i#4', 'Ring', 'r')])
    const { move } = await run([own('/Shared.d2i#2', 'Shako', 's'), own('/Shared.d2i#5', 'Ring', 'r')])
    expect(stash).toHaveBeenCalledWith('/Shared.d2i')
    expect(characterSheet).not.toHaveBeenCalled()
    expect(move.mock.calls.map(([id, hash]) => [id, hash])).toEqual([
      ['/Shared.d2i#2', 's'],
      ['/Shared.d2i#4', 'r'],
    ])
  })

  it("prend, parmi des objets identiques, le premier qui n'a pas encore été déplacé", async () => {
    const gem = (id: string, over: Partial<ItemRecord> = {}) =>
      rec(id, 'Perfect Ruby', { contentHash: 'hash-gem', ...over })
    // le premier rubis va dans le coffre personnel d'Azula, à la case (0, 0) : il reste dans la fiche relue
    characterSheet.mockResolvedValue(sheet(gem('/Azula#1', { location: 'stash', x: 0, y: 0 }), gem('/Azula#2')))
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview({ location: 'stash', x: 0, y: 0 }))
    const w = await open([gem('/Azula#1', { x: 3 }), gem('/Azula#2', { x: 4 })])
    await choose(w, '/Azula', 'stash')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls.map(([id]) => id)).toEqual(['/Azula#1', '/Azula#2'])
  })

  it("s'arrête, en nommant l'objet, quand l'objet suivant n'est plus chez son propriétaire", async () => {
    characterSheet.mockResolvedValue(sheet())
    togglePick(SHAKO)
    togglePick(RING)
    const { w, move } = await run([SHAKO, RING])

    expect(move).toHaveBeenCalledOnce()
    expect(w.get('.stopped').text()).toBe('Move stopped. Ring: the item is no longer in Azula')
    expect(isPicked('/Azula#1')).toBe(false)
    expect(isPicked('/Azula#2')).toBe(true)
    expect(store.revision).toBe(1)
    expect(w.emitted('close')).toBeUndefined()
  })

  it("s'arrête aussi quand la fiche de la source ne peut pas être relue", async () => {
    characterSheet.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const { w, move } = await run([SHAKO, RING])
    expect(move).toHaveBeenCalledOnce()
    expect(w.get('.stopped').text()).toBe('Move stopped. Ring: Backend unreachable')
  })

  it('affiche le refus d’un fichier illisible comme les autres', async () => {
    vi.spyOn(api, 'moveItem').mockRejectedValue(new ApiError(409, 'SAVE_UNREADABLE', 'The save cannot be read'))
    const w = await open([SHAKO])
    await choose(w, 'Mules/Bob', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(w.get('.stopped').text()).toBe('Move stopped. Shako: The save cannot be read')
  })
})

describe('fenêtre de déplacement : fermeture', () => {
  it('se ferme sans rien déplacer par « Cancel », bouton encadré', async () => {
    const move = vi.spyOn(api, 'moveItem')
    const w = await open()
    const cancel = w.get('.actions button:not(.primary)')
    expect(cancel.text()).toBe('Cancel')
    expect(cancel.classes()).not.toContain('ghost')
    await cancel.trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
    expect(move).not.toHaveBeenCalled()
  })

  it('se ferme par un clic sur le fond, mais pas par un clic dans la fenêtre', async () => {
    const w = await open()
    await w.get('[role="dialog"]').trigger('mousedown')
    expect(w.emitted('close')).toBeUndefined()
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('se ferme par la touche Échap', async () => {
    const w = await open()
    await w.get('[role="dialog"]').trigger('keydown', { key: 'Escape' })
    expect(w.emitted('close')).toHaveLength(1)
  })
})
