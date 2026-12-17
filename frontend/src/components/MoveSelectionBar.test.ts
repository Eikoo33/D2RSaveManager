import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type ItemRecord, type Status } from '../api'
import { favourites } from '../favourites'
import { store } from '../store'
import { clearPicks, pickCount, togglePick } from '../selection'
import ItemMoveDialog from './ItemMoveDialog.vue'
import MoveSelectionBar from './MoveSelectionBar.vue'

const rec = (id: string, ownerId = '/Azula') =>
  ({ id, item: { name: id }, location: 'inventory', ownerId }) as ItemRecord

// les vues qui suivent les favoris se ferment après chaque test : la suivante les relit à son ouverture
enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  favourites.lists = []
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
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

describe('boutons de la barre de sélection', () => {
  it("« Unselect all », « Move to… », « Add to a list… » : le tampon se remplit depuis la ligne de l'objet", () => {
    togglePick(rec('/Azula#1'))
    expect(mount(MoveSelectionBar).findAll('.move-selection button').map((b) => b.text())).toEqual([
      'Unselect all',
      'Move to…',
      'Add to a list…',
    ])
    store.status = { language: 'fr' } as Status
    expect(mount(MoveSelectionBar).findAll('.move-selection button').map((b) => b.text())).toEqual([
      'Tout décocher',
      'Déplacer vers…',
      'Ajouter à une liste…',
    ])
  })
})

describe('infobulles des boutons de la barre de sélection', () => {
  it('disent ce que fait chaque bouton, en anglais puis en français', () => {
    togglePick(rec('/Azula#1'))
    const titles = () => mount(MoveSelectionBar).findAll('.move-selection button').map((b) => b.attributes('title'))
    expect(titles()).toEqual([
      'Untick every selected item',
      'Choose where to move the selected items',
      'Add the selected items to a favourite list',
    ])
    store.status = { language: 'fr' } as Status
    expect(titles()).toEqual([
      'Décoche tous les objets sélectionnés',
      'Choisir où déplacer les objets sélectionnés',
      'Ajouter les objets sélectionnés à une liste de favoris',
    ])
  })
})

describe('« Add to a list… » de la barre de sélection', () => {
  const SHAKO = { ...rec('/Bob#2', '/Bob'), item: { name: 'Shako' }, compact: false } as ItemRecord
  const BER = { ...rec('/Azula#1'), item: { name: 'Rune Ber' }, compact: true } as ItemRecord
  const RING = { ...rec('/Azula#3'), item: { name: 'Anneau' }, compact: false } as ItemRecord
  const LISTS = [
    { name: 'Build', entries: [] },
    { name: 'Runes', entries: [] },
  ]

  /** barre montée avec le Shako, la Ber (compacte) et l'anneau choisis, et les listes lues */
  async function mountBar() {
    vi.spyOn(api, 'favourites').mockResolvedValue({ lists: LISTS })
    togglePick(SHAKO)
    togglePick(BER)
    togglePick(RING)
    const w = mount(MoveSelectionBar, { attachTo: document.body })
    await flushPromises()
    return w
  }
  const trigger = (w: ReturnType<typeof mount>) => w.get('button.add-to-list')

  it('est un bouton encadré qui ouvre le menu des listes lues : un bouton par liste, puis « New list… »', async () => {
    const w = await mountBar()
    const b = trigger(w)
    expect(b.text()).toBe('Add to a list…')
    expect(b.classes()).toContain('small')
    expect(b.classes()).not.toContain('ghost')
    expect(b.attributes('aria-haspopup')).toBe('menu')
    expect(b.attributes('aria-expanded')).toBe('false')
    expect(w.find('[role="menu"]').exists()).toBe(false)

    await b.trigger('click')

    expect(b.attributes('aria-expanded')).toBe('true')
    const items = w.findAll('[role="menu"] [role="menuitem"]')
    expect(items.map((i) => i.text())).toEqual(['Build', 'Runes', 'New list…'])
    expect(w.findAll('[role="menu"] input[type="checkbox"]')).toHaveLength(0)
    expect(document.activeElement).toBe(items[0]!.element)
    w.unmount()
  })

  it('une liste y ajoute les objets choisis, dans leur ordre, résume dans un toast et ferme le menu', async () => {
    const w = await mountBar()
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue({ lists: LISTS })
    await trigger(w).trigger('click')
    await w.findAll('[role="menu"] [role="menuitem"]')[1]!.trigger('click')
    await flushPromises()

    expect(add.mock.calls).toEqual([
      ['Runes', '/Bob#2'],
      ['Runes', '/Azula#3'],
    ])
    expect(store.toasts.map((t) => t.text)).toEqual([
      'Added to Runes: Shako, Anneau. Cannot be a favourite: Rune Ber.',
    ])
    expect(w.find('[role="menu"]').exists()).toBe(false)
    expect(pickCount()).toBe(3)
    w.unmount()
  })

  it('« New list… » crée la liste au nom rogné, puis y ajoute les objets choisis', async () => {
    const w = await mountBar()
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: LISTS })
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue({ lists: LISTS })
    await trigger(w).trigger('click')
    await w.get('[role="menu"] button.new').trigger('click')
    await w.get('[role="menu"] input[type="text"]').setValue('  Sorc ')
    await w.get('[role="menu"] form').trigger('submit')
    await flushPromises()

    expect(create).toHaveBeenCalledWith('Sorc')
    expect(add.mock.calls).toEqual([
      ['Sorc', '/Bob#2'],
      ['Sorc', '/Azula#3'],
    ])
    expect(w.find('[role="menu"]').exists()).toBe(false)
    w.unmount()
  })

  it('se ferme par Échap (le clavier revient au bouton), un clic ailleurs ou un second clic', async () => {
    const w = await mountBar()
    await trigger(w).trigger('click')
    await w.get('[role="menu"]').trigger('keydown', { key: 'Escape' })
    expect(w.find('[role="menu"]').exists()).toBe(false)
    expect(document.activeElement).toBe(trigger(w).element)
    await trigger(w).trigger('click')
    document.body.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(w.find('[role="menu"]').exists()).toBe(false)
    await trigger(w).trigger('click')
    await trigger(w).trigger('click')
    expect(w.find('[role="menu"]').exists()).toBe(false)
    w.unmount()
  })

  it("montre un refus du backend dans un toast d'erreur", async () => {
    const w = await mountBar()
    vi.spyOn(api, 'addFavourite').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'Objet introuvable'))
    await trigger(w).trigger('click')
    await w.findAll('[role="menu"] [role="menuitem"]')[0]!.trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Objet introuvable']])
    w.unmount()
  })
})
