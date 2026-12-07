import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type DescribedItem, type ItemPage, type ItemRecord, type Status } from '../api'
import { SEARCH_EXAMPLES } from '../i18n'
import { store } from '../store'
import ItemsView from './ItemsView.vue'

const EMPTY: ItemPage = {
  total: 0,
  entryTotal: 0,
  page: 0,
  size: 150,
  entries: [],
  categories: [],
  qualities: [],
  owners: [],
}

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  vi.spyOn(api, 'items').mockResolvedValue(EMPTY)
})

describe('boutons à texte des filtres', () => {
  it('les exemples de recherche et « Reset » sont encadrés (pas « ghost »)', async () => {
    const w = mount(ItemsView)
    await flushPromises()
    const examples = w.findAll('.examples button')
    expect(examples.map((b) => b.text())).toEqual(SEARCH_EXAMPLES.en)
    for (const b of examples) expect(b.classes()).toEqual(['small'])
    const reset = w.findAll('.filters > button').at(-1)!
    expect(reset.text()).toBe('Reset filters')
    expect(reset.classes()).not.toContain('ghost')
  })
})

function record(id: string): ItemRecord {
  const item = {
    name: `Objet ${id}`,
    baseName: `Objet ${id}`,
    code: 'hax',
    category: 'weap',
    quality: 'magic',
    properties: [],
    setBonuses: [],
    socketed: [],
  } as unknown as DescribedItem
  return { id, item, ownerType: 'character', ownerId: 'c', ownerName: 'Perso' } as ItemRecord
}

describe('navigation au clavier', () => {
  const PAGE: ItemPage = {
    ...EMPTY,
    total: 2,
    entryTotal: 2,
    entries: [
      { key: 'item:a', items: [record('a')] },
      { key: 'item:b', items: [record('b')] },
    ],
  }

  it('fait défiler la liste jusqu\'à la ligne sélectionnée par les flèches, pas au clic', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(PAGE)
    if (!Element.prototype.scrollIntoView) Element.prototype.scrollIntoView = () => {}
    const scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    const w = mount(ItemsView)
    await flushPromises()

    await w.findAll('.list .row')[1].trigger('click')
    await flushPromises()
    expect(scroll).not.toHaveBeenCalled()

    await w.find('.layout').trigger('keydown', { key: 'ArrowUp' })
    await flushPromises()
    expect(scroll).toHaveBeenCalledTimes(1)
    expect(scroll).toHaveBeenCalledWith({ block: 'nearest' })
    const row = scroll.mock.contexts[0] as Element
    expect(row.classList.contains('sel')).toBe(true)
    expect(row.textContent).toContain('Objet a')

    await w.find('.layout').trigger('keydown', { key: 'ArrowDown' })
    await flushPromises()
    expect(scroll).toHaveBeenCalledTimes(2)
    expect((scroll.mock.contexts[1] as Element).textContent).toContain('Objet b')
  })
})
