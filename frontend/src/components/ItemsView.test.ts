import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type ItemPage, type Status } from '../api'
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
