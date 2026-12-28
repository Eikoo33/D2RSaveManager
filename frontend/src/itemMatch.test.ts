/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { ItemRecord } from './api'
import { itemFilter, leftOut } from './itemMatch'

const record = (name: string, baseName: string, properties: string[]) =>
  ({ item: { name, baseName, properties } }) as unknown as ItemRecord

const SHAKO = record('Harlequin Crest', 'Shako', ['+2 to All Skills', '50% Better Chance of Getting Magic Items'])
const SWORD = record('Épée de Maître', 'Épée longue', ['+50% de dégâts améliorés'])

describe('filter of the items of a sheet', () => {
  it('keeps every item while the filter is empty or blank', () => {
    expect(['', '   '].map((text) => itemFilter(text)(SHAKO))).toEqual([true, true])
  })

  it('looks for the text in the name, the base and the properties of an item', () => {
    expect(['Harlequin', 'Shako', 'Magic Items', 'Ring'].map((text) => itemFilter(text)(SHAKO))).toEqual([
      true,
      true,
      true,
      false,
    ])
  })

  it('wants every word, in any order, wherever each one is', () => {
    expect(itemFilter(' skills   shako crest ')(SHAKO)).toBe(true)
    expect(itemFilter('shako ring')(SHAKO)).toBe(false)
  })

  it('ignores the case and the accents, in the filter and in the item', () => {
    expect(itemFilter('epee MAITRE')(SWORD)).toBe(true)
    expect(itemFilter('hârlequin')(SHAKO)).toBe(true)
  })

  it('finds a ligature by its two letters, and the two letters by the ligature', () => {
    const eye = record('Œil sans paupière de Tal Rasha', 'Orbe', ['+1 aux compétences'])
    const nagel = record('Naegelring', 'Anneau', [])
    const found = (text: string) => [eye, nagel].filter(itemFilter(text)).map((r) => r.item.name)
    expect(['oeil', 'œil', 'OEIL', 'nægel', 'orbe'].map(found)).toEqual([
      [eye.item.name],
      [eye.item.name],
      [eye.item.name],
      [nagel.item.name],
      [eye.item.name],
    ])
  })

  it('finds a curly apostrophe by a straight one, and a straight one by a curly one', () => {
    const etlich = record('L’Œil d’Etlich', 'Amulette', [])
    const khalim = record("Khalim's Eye", 'Eye', [])
    const found = (text: string) => [etlich, khalim].filter(itemFilter(text)).map((r) => r.item.name)
    expect(["l'oeil", 'l’œil', 'khalim’s'].map(found)).toEqual([
      [etlich.item.name],
      [etlich.item.name],
      [khalim.item.name],
    ])
  })
})

describe('items left out by a filter', () => {
  const items = [
    { ...SHAKO, id: 'shako' },
    { ...SWORD, id: 'epee' },
  ]

  it('gives the ids of the items that do not match, in their order', () => {
    expect(leftOut('shako', items)).toEqual(['epee'])
    expect(leftOut('ring', items)).toEqual(['shako', 'epee'])
  })

  it('leaves none out while the filter is empty or blank', () => {
    expect(['', '  '].map((text) => leftOut(text, items))).toEqual([[], []])
  })
})
