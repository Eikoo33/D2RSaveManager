import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemRecord, Status } from '../api'
import { store } from '../store'
import ItemResultRow from './ItemResultRow.vue'

const RECORD = {
  id: 'Shako',
  item: { name: 'Harlequin Crest', baseName: 'Shako', category: 'helm', quality: 'unique', qualityLabel: 'Unique' },
  ownerType: 'character',
  ownerId: 'c1',
  ownerName: 'Lydia',
  location: 'inventory',
  locationLabel: 'Inventory',
} as ItemRecord

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  store.navigate = null
})

const show = (props: { selected?: boolean; child?: boolean } = {}) =>
  mount(ItemResultRow, { props: { record: RECORD, ...props }, global: { stubs: ['ItemBadges', 'ItemTypeIcon'] } })

describe('row of a result', () => {
  it('holds the row, then the buffer button and the favourite buttons beside it, never inside', () => {
    const w = show()
    expect(w.classes()).toEqual(['result'])
    expect([...w.element.children].map((c) => c.classList[c.classList.length - 1])).toEqual([
      'row',
      'buffer-toggle',
      'favourite-buttons',
    ])
    expect(w.find('.row button').exists()).toBe(false)
  })

  it.each([
    [{}, ['row']],
    [{ selected: true }, ['row', 'sel']],
    [{ child: true }, ['row', 'child']],
    [{ selected: true, child: true }, ['row', 'sel', 'child']],
  ])('marks the item shown and the copy of an open group: %o', (props, classes) => {
    expect(show(props).get('button.row').classes()).toEqual(classes)
  })

  it('asks for its selection on a click', async () => {
    const w = show()
    await w.get('.row').trigger('click')
    expect(w.emitted('select')).toHaveLength(1)
  })

  it('is not selected by a click on its owner', async () => {
    const w = show()
    await w.get('.owner-link').trigger('click')
    expect(w.emitted('select')).toBeUndefined()
    expect(store.navigate).toEqual({ kind: 'character', id: 'c1', itemId: 'Shako' })
  })
})
