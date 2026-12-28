/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemRecord, Status } from '../../api'
import { ITEMS, text } from '../../stashSheet.fixture'
import { store } from '../../store'
import StashStacks from './StashStacks.vue'

const at = (location: string) => ITEMS.filter((r) => r.location === location)
const open = (items: ItemRecord[], filter = '', loading = false) =>
  mount(StashStacks, { props: { items, loading, filter } })
type W = ReturnType<typeof open>
const groups = (w: W) =>
  w.findAll('.subgroup').map((g) => ({
    title: g.find('.subgroup-title').exists() ? text(g.get('.subgroup-title').text()) : null,
    stacks: g.findAll('.stack').map((s) => `${s.get('.stack-name').text()} ${s.get('.qty').text()}`),
  }))

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('stacks of the Runes, Gems and Materials tabs of a shared stash', () => {
  it('orders the runes as the game does, without a sub-category, each with its image', () => {
    const w = open(at('stash-runes'))
    expect(groups(w)).toEqual([{ title: null, stacks: ['El Rune ×3', 'Lem Rune ×2'] }])
    expect(w.get('.stack').attributes('title')).toBe('El Rune')
    expect(w.get('.stack img.stack-icon').attributes('src')).toBeTruthy()
  })

  it('orders the gems by type then by quality, the skulls apart', () => {
    expect(groups(open(at('stash-gems')))).toEqual([
      { title: 'Amethyst (5)', stacks: ['Flawless Amethyst ×4', 'Perfect Amethyst ×1'] },
      { title: 'Topaz (1)', stacks: ['Chipped Topaz ×1'] },
      { title: 'Skull (2)', stacks: ['Perfect Skull ×2'] },
    ])
  })

  it('orders the materials by family, the unknown ones at the end by name and without an image', () => {
    const w = open(at('stash-materials'))
    expect(groups(w)).toEqual([
      { title: 'Keys (4)', stacks: ['Key of Terror ×3', 'Key of Hate ×1'] },
      { title: 'Organs (1)', stacks: ["Mephisto's Brain ×1"] },
      { title: 'Other (2)', stacks: ['Alpha ×1', 'Zeta ×1'] },
    ])
    expect(w.findAll('.stack').at(-1)!.find('img').exists()).toBe(false)
  })

  it.each([
    ['en', '2 types · 5 in total', '1 type · 3 in total'],
    ['fr', '2 types · 5 au total', '1 type · 3 au total'],
  ] as const)('sums up beside the filter the types shown and their quantity, in %s', async (language, all, one) => {
    store.status = { language } as Status
    const w = open(at('stash-runes'))
    expect(w.get('.total').text()).toBe(all)
    await w.setProps({ filter: 'el rune' })
    expect(w.get('.total').text()).toBe(one)
  })

  it('sends the text typed in the filter, and says when nothing matches, without a total', async () => {
    const w = open(at('stash-runes'))
    expect(w.get('input.filter').attributes('placeholder')).toBe('Filter items…')
    await w.get('input.filter').setValue('zod')
    expect(w.emitted('update:filter')).toEqual([['zod']])
    await w.setProps({ filter: 'zod' })
    expect(w.get('.list .empty').text()).toBe('No items')
    expect(w.find('.total').exists()).toBe(false)
  })

  it('shows "Loading…" until the stash is read', () => {
    expect(open([], '', true).get('.list .empty').text()).toBe('Loading…')
  })
})
