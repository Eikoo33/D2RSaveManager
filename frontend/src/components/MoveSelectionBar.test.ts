import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type ItemRecord, type Status } from '../api'
import { store } from '../store'
import { clearPicks, pickCount, togglePick } from '../selection'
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

describe('boutons de la barre de sélection', () => {
  it('« Unselect all » et « Move to… » seulement : le tampon se remplit depuis la ligne de chaque objet', () => {
    togglePick(rec('/Azula#1'))
    expect(mount(MoveSelectionBar).findAll('.move-selection button').map((b) => b.text())).toEqual([
      'Unselect all',
      'Move to…',
    ])
    store.status = { language: 'fr' } as Status
    expect(mount(MoveSelectionBar).findAll('.move-selection button').map((b) => b.text())).toEqual([
      'Tout décocher',
      'Déplacer vers…',
    ])
  })
})

describe('infobulles des boutons de la barre de sélection', () => {
  it('disent ce que fait chaque bouton, en anglais puis en français', () => {
    togglePick(rec('/Azula#1'))
    const titles = () => mount(MoveSelectionBar).findAll('.move-selection button').map((b) => b.attributes('title'))
    expect(titles()).toEqual(['Untick every selected item', 'Choose where to move the selected items'])
    store.status = { language: 'fr' } as Status
    expect(titles()).toEqual(['Décoche tous les objets sélectionnés', 'Choisir où déplacer les objets sélectionnés'])
  })
})
