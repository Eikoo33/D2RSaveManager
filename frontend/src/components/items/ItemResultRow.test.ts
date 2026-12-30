/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemRecord, Status } from '../../api'
import { store } from '../../store'
import FolderBadge from '../common/owner/FolderBadge.vue'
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

const show = (props: { record?: ItemRecord; selected?: boolean; child?: boolean; differences?: string[] } = {}) =>
  mount(ItemResultRow, { props: { record: RECORD, ...props }, global: { stubs: ['ItemBadges', 'ItemTypeIcon'] } })

describe('row of a result', () => {
  /** last class of each child of an element */
  const children = (e: Element) => [...e.children].map((c) => c.classList[c.classList.length - 1])

  it('holds the row, then the column of the buffer and favourite buttons beside it, never inside', () => {
    const w = show()
    expect(w.classes()).toEqual(['result', 'item-line'])
    expect(children(w.element)).toEqual(['row', 'row-buttons'])
    expect(children(w.get('.row-buttons').element)).toEqual(['buffer-toggle', 'favourite-buttons'])
    expect(w.find('.row button').exists()).toBe(false)
  })

  it('keeps the column of the buttons when the item cannot go into the buffer', () => {
    const w = show({ record: { ...RECORD, compact: true } })
    expect(children(w.element)).toEqual(['row', 'row-buttons'])
    expect(children(w.get('.row-buttons').element)).toEqual(['favourite-buttons'])
  })

  it.each([
    [{}, ['row']],
    [{ selected: true }, ['row', 'sel']],
    [{ child: true }, ['row', 'child']],
    [{ selected: true, child: true }, ['row', 'sel', 'child']],
  ])('marks the item shown and the copy of an open group: %o', (props, classes) => {
    expect(show(props).get('button.row').classes()).toEqual(classes)
  })

  it('writes under the status marks the lines that differ from the other copies, on one text', () => {
    const w = show({ child: true, differences: ['Defense: 141', '+2 to Critical Strike'] })
    const lines = w.get('.col-props > .differences')
    expect(lines.text()).toBe('Defense: 141 · +2 to Critical Strike')
    expect(lines.element.previousElementSibling!.tagName.toLowerCase()).toBe('item-badges-stub')
  })

  it.each([[undefined], [[]]])('writes no line without a difference: %o', (differences) => {
    expect(show({ differences }).find('.differences').exists()).toBe(false)
  })

  it('names the folder of an archived owner alone, its sentence on hover', () => {
    const badge = show({ record: { ...RECORD, archived: true, folder: 'old' } }).getComponent(FolderBadge)
    expect(badge.get('.folder-name').text()).toBe('old')
    expect(badge.attributes('title')).toBe('Archived in “old”')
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
