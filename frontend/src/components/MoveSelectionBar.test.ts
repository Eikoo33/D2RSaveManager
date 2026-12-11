import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type ItemRecord, type Status } from '../api'
import { dialog } from '../dialogs'
import { store } from '../store'
import { clearPicks, pickCount, pickedItems, togglePick } from '../selection'
import ItemMoveDialog from './ItemMoveDialog.vue'
import MoveSelectionBar from './MoveSelectionBar.vue'

const rec = (id: string, ownerId = '/Azula') =>
  ({ id, item: { name: id }, location: 'inventory', ownerId }) as ItemRecord

beforeEach(() => {
  store.status = { language: 'en' } as Status
  clearPicks()
})

describe('barre de la sélection à déplacer', () => {
  it("n'apparaît pas tant qu'aucun objet n'est choisi", () => {
    const w = mount(MoveSelectionBar)
    expect(w.find('.move-selection').exists()).toBe(false)
  })

  it("montre le nombre d'objets choisis, au singulier puis au pluriel", async () => {
    togglePick(rec('/Azula#1'))
    const w = mount(MoveSelectionBar)
    expect(w.find('.move-selection').exists()).toBe(true)
    expect(w.find('.move-selection .count').text()).toBe('1 item selected')

    togglePick(rec('/Bob#2', '/Bob'))
    await w.vm.$nextTick()
    expect(w.find('.move-selection .count').text()).toBe('2 items selected')
  })

  it('en français', async () => {
    store.status = { language: 'fr' } as Status
    togglePick(rec('/Azula#1'))
    const w = mount(MoveSelectionBar)
    expect(w.find('.move-selection').exists()).toBe(true)
    expect(w.find('.move-selection .count').text()).toBe('1 objet sélectionné')
    expect(w.find('.move-selection button').text()).toBe('Tout décocher')

    togglePick(rec('/Azula#2'))
    await w.vm.$nextTick()
    expect(w.find('.move-selection .count').text()).toBe('2 objets sélectionnés')
  })

  it('« Unselect all » est un bouton encadré qui vide la sélection et cache la barre', async () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Bob#2', '/Bob'))
    const w = mount(MoveSelectionBar)
    const button = w.find('.move-selection button')
    expect(button.exists()).toBe(true)
    expect(button.text()).toBe('Unselect all')
    expect(button.classes()).not.toContain('ghost')

    await button.trigger('click')

    expect(pickCount()).toBe(0)
    expect(w.find('.move-selection').exists()).toBe(false)
  })
})

describe('« Move to… » de la barre de sélection', () => {
  beforeEach(() => {
    vi.spyOn(api, 'characters').mockResolvedValue([])
    vi.spyOn(api, 'stashes').mockResolvedValue([])
  })

  /** bouton « Move to… » de la barre, qui doit exister */
  function moveTo(w: ReturnType<typeof mount>) {
    const button = w.findAll('.move-selection button').find((b) => b.text() === 'Move to…')
    expect(button, 'bouton « Move to… »').toBeDefined()
    return button!
  }

  it('est un bouton encadré, en français aussi', async () => {
    togglePick(rec('/Azula#1'))
    expect(moveTo(mount(MoveSelectionBar)).classes()).not.toContain('ghost')
    store.status = { language: 'fr' } as Status
    const w = mount(MoveSelectionBar)
    expect(w.findAll('.move-selection button').map((b) => b.text())).toContain('Déplacer vers…')
  })

  it('ouvre la fenêtre de déplacement des objets choisis, dans leur ordre', async () => {
    const shako = rec('/Bob#2', '/Bob')
    const ring = rec('/Azula#1')
    togglePick(shako)
    togglePick(ring)
    const w = mount(MoveSelectionBar)
    expect(w.findComponent(ItemMoveDialog).exists()).toBe(false)

    await moveTo(w).trigger('click')
    await flushPromises()

    expect(w.findComponent(ItemMoveDialog).props('items')).toEqual([shako, ring])
  })

  it('reste ouverte quand la sélection se vide pendant le déplacement, puis se ferme à sa demande', async () => {
    togglePick(rec('/Azula#1'))
    const w = mount(MoveSelectionBar)
    await moveTo(w).trigger('click')
    await flushPromises()

    clearPicks()
    await flushPromises()
    expect(w.findComponent(ItemMoveDialog).exists()).toBe(true)

    w.findComponent(ItemMoveDialog).vm.$emit('close')
    await flushPromises()
    expect(w.findComponent(ItemMoveDialog).exists()).toBe(false)
  })
})

describe('« Put in the buffer » de la barre de sélection', () => {
  let add: ReturnType<typeof vi.spyOn>

  beforeEach(() => {
    store.toasts.splice(0)
    dialog.current = null
    add = vi.spyOn(api, 'addToBuffer').mockResolvedValue({ entries: [], removed: [], unverified: [] })
  })

  /** bouton « Put in the buffer » de la barre, qui doit exister */
  function toBuffer(w: ReturnType<typeof mount>) {
    const button = w.findAll('.move-selection button').find((b) => b.text() === 'Put in the buffer')
    expect(button, 'bouton « Put in the buffer »').toBeDefined()
    return button!
  }
  const toasts = () => store.toasts.map((t) => [t.kind, t.text])

  it('est un bouton encadré, après « Move to… », en français aussi', () => {
    togglePick(rec('/Azula#1'))
    expect(toBuffer(mount(MoveSelectionBar)).classes()).not.toContain('ghost')
    store.status = { language: 'fr' } as Status
    const w = mount(MoveSelectionBar)
    expect(w.findAll('.move-selection button').map((b) => b.text())).toEqual([
      'Tout décocher',
      'Déplacer vers…',
      'Mettre dans le tampon',
    ])
  })

  it("met l'objet choisi dans le tampon, le retire de la sélection et le confirme, sans rien rafraîchir", async () => {
    store.revision = 0
    togglePick(rec('/Azula#1'))
    const w = mount(MoveSelectionBar)
    await toBuffer(w).trigger('click')
    await flushPromises()
    expect(add).toHaveBeenCalledWith('/Azula#1')
    expect(pickCount()).toBe(0)
    expect(toasts()).toEqual([['ok', '/Azula#1 put in the buffer']])
    expect(store.revision).toBe(0)
    expect(dialog.current).toBeNull()
  })

  it('le confirme en français', async () => {
    store.status = { language: 'fr' } as Status
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Azula#2'))
    const w = mount(MoveSelectionBar)
    await w.findAll('.move-selection button').find((b) => b.text() === 'Mettre dans le tampon')!.trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['ok', '2 objets mis dans le tampon']])
  })

  it('met les objets choisis un par un, dans leur ordre, sans s’arrêter au premier refus', async () => {
    const shako = rec('/Bob#2', '/Bob')
    const jewel = rec('/Azula#3')
    const ring = rec('/Azula#1')
    togglePick(shako)
    togglePick(jewel)
    togglePick(ring)
    add
      .mockResolvedValueOnce({ entries: [], removed: [], unverified: [] })
      .mockRejectedValueOnce(new ApiError(409, 'SOURCE_NOT_ALLOWED', 'Items cannot leave the belt.'))
      .mockResolvedValueOnce({ entries: [], removed: [], unverified: [] })
    await toBuffer(mount(MoveSelectionBar)).trigger('click')
    await flushPromises()
    expect(add.mock.calls).toEqual([['/Bob#2'], ['/Azula#3'], ['/Azula#1']])
    expect(toasts()).toEqual([
      ['ok', '2 items put in the buffer'],
      ['error', '/Azula#3: Items cannot leave the belt.'],
    ])
    expect(pickedItems()).toEqual([jewel])
  })

  it("ne confirme rien quand aucun objet n'est entré dans le tampon, et nomme chaque refus", async () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Azula#2'))
    add.mockRejectedValue(new ApiError(409, 'ALREADY_IN_BUFFER', 'The item is already in the buffer.'))
    await toBuffer(mount(MoveSelectionBar)).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([
      ['error', '/Azula#1: The item is already in the buffer.'],
      ['error', '/Azula#2: The item is already in the buffer.'],
    ])
    expect(pickCount()).toBe(2)
  })
})
