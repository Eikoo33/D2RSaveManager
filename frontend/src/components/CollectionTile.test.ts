import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { CollectionEntry, Status } from '../api'
import { itemIcon, itemImage } from '../itemIcons'
import { store } from '../store'
import CollectionTile from './CollectionTile.vue'

/** entrée du mur : un unique possédé, sauf ce que `over` change */
function entry(over: Partial<CollectionEntry> = {}): CollectionEntry {
  return {
    key: 'unique:0',
    name: 'The Gnasher',
    code: 'hax',
    category: 'weap',
    uniqueId: 0,
    setItemId: null,
    runes: [],
    state: 'owned',
    find: { foundAt: 1, origin: 'scan', source: null, novelty: false },
    copies: [],
    ...over,
  }
}

const missing = (over: Partial<CollectionEntry> = {}) => entry({ state: 'missing', find: null, ...over })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('tuile du mur de la collection', () => {
  it('montre une entrée trouvée par son image et son nom, dans un bouton qui dit son état', () => {
    const w = mount(CollectionTile, { props: { entry: entry() } })
    const button = w.get('button')
    expect(button.classes()).toContain('owned')
    expect(button.attributes('aria-label')).toBe('The Gnasher (found)')
    expect(button.attributes('title')).toBe('The Gnasher (found)')
    expect(w.get('img').attributes('src')).toBe(itemImage('hax', { uniqueId: 0 }))
    expect(w.get('.name').text()).toBe('The Gnasher')
    expect(w.get('.name').classes()).toContain('q-unique')
    expect(w.find('.gone').exists()).toBe(false)
    expect(w.find('.new').exists()).toBe(false)
  })

  it('n’ouvre rien au clic sur une entrée manquante', async () => {
    const w = mount(CollectionTile, { props: { entry: missing() } })
    await w.get('.tile').trigger('click')
    expect(w.emitted('open')).toBeUndefined()
  })

  it('montre une entrée manquante grisée, sans bouton, avec son nom et son état', () => {
    const w = mount(CollectionTile, { props: { entry: missing({ key: 'set:139', name: 'Codex', setItemId: 139 }) } })
    expect(w.find('button').exists()).toBe(false)
    const tile = w.get('.tile')
    expect(tile.classes()).toContain('missing')
    expect(tile.attributes('role')).toBe('img')
    expect(tile.attributes('aria-label')).toBe('Codex (missing)')
    expect(w.get('.name').classes()).toContain('q-set')
  })

  it('marque discrètement une entrée trouvée qui n’est plus possédée', () => {
    const w = mount(CollectionTile, { props: { entry: entry({ state: 'notOwned' }) } })
    const button = w.get('button')
    expect(button.classes()).toContain('notOwned')
    expect(button.attributes('aria-label')).toBe('The Gnasher (found, no longer owned)')
    expect(w.get('.gone').attributes('aria-hidden')).toBe('true')
  })

  it('marque une nouveauté, et la dit dans le nom accessible', () => {
    const find = { foundAt: 1, origin: 'chronicle' as const, source: null, novelty: true }
    const w = mount(CollectionTile, { props: { entry: entry({ find }) } })
    expect(w.get('button').classes()).toContain('novelty')
    expect(w.get('button').attributes('aria-label')).toBe('The Gnasher (found, new find)')
    expect(w.get('.new').text()).toBe('New')
  })

  it('dessine un mot runique par ses runes côte à côte, dans l’ordre, et son nom dessous', () => {
    const runeword = entry({
      key: 'runeword:spirit',
      name: 'Spirit',
      code: null,
      category: null,
      uniqueId: null,
      runes: ['r07', 'r10', 'r09', 'r11'],
    })
    const w = mount(CollectionTile, { props: { entry: runeword } })
    expect(w.get('.tile').classes()).toContain('runeword')
    expect(w.findAll('img').map((i) => i.attributes('src'))).toEqual(['r07', 'r10', 'r09', 'r11'].map(itemIcon))
    expect(w.get('.name').text()).toBe('Spirit')
    expect(w.get('.name').classes()).toContain('q-runeword')
  })

  it('dessine le pictogramme de sa catégorie pour une rune ou un objet sans image', () => {
    const w = mount(CollectionTile, {
      props: { entry: missing({ key: 'runeword:x', code: null, category: null, runes: ['zzz'] }) },
    })
    expect(w.find('img').exists()).toBe(false)
    expect(w.findAll('svg.pic-svg')).toHaveLength(1)
    const rune = mount(CollectionTile, {
      props: { entry: missing({ key: 'rune:zzz', code: 'zzz', category: 'rune', uniqueId: null }) },
    })
    expect(rune.get('.name').classes()).toContain('q-rune')
    expect(rune.findAll('svg.pic-svg')).toHaveLength(1)
  })

  it('émet l’ouverture avec son bouton, et se dit affichée', async () => {
    const w = mount(CollectionTile, { props: { entry: entry(), shown: true } })
    expect(w.get('button').classes()).toContain('shown')
    await w.get('button').trigger('click')
    expect(w.emitted('open')).toEqual([[w.get('button').element]])
  })

  it('écrit plus petit un nom dont un mot sortirait de la tuile, et garde la taille des autres', () => {
    const long = mount(CollectionTile, { props: { entry: entry({ name: 'Messerschmidt’s Reaver' }) } })
    expect(long.get('.name').classes()).toContain('tightest')
    const short = mount(CollectionTile, { props: { entry: entry() } })
    expect(short.get('.name').classes()).toEqual(['name', 'q-unique'])
  })

  it('garde la taille du nom d’un mot runique, dont la tuile s’élargit', () => {
    const runeword = entry({ key: 'runeword:x', name: 'Messerschmidt’s Reaver', runes: ['r07'] })
    const w = mount(CollectionTile, { props: { entry: runeword } })
    expect(w.get('.name').classes()).toEqual(['name', 'q-runeword'])
  })

  it('suit la langue de l’interface pour son état', () => {
    store.status!.language = 'fr'
    const w = mount(CollectionTile, { props: { entry: entry({ state: 'notOwned' }) } })
    expect(w.get('button').attributes('aria-label')).toBe('The Gnasher (trouvé, plus possédé)')
  })
})
