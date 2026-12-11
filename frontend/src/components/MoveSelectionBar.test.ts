import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemRecord, Status } from '../api'
import { store } from '../store'
import { clearPicks, pickCount, togglePick } from '../selection'
import MoveSelectionBar from './MoveSelectionBar.vue'

const rec = (id: string, ownerId = '/Azula') => ({ id, location: 'inventory', ownerId }) as ItemRecord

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
