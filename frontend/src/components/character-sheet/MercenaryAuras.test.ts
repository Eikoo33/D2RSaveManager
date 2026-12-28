/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { MercenaryAura, Status } from '../../api'
import { store } from '../../store'
import conviction from '../../assets/skills/conviction.png'
import MercenaryAuras from './MercenaryAuras.vue'

/** line of the composition of an aura: an item of the mercenary and the level it gives */
const source = (name: string, itemId: string, value: number) => ({
  kind: 'item' as const,
  name,
  pieces: null,
  itemId,
  value,
})

/** Conviction 12 + 3: two items give the same aura, their levels add up */
const CONVICTION: MercenaryAura = {
  skill: 'Conviction',
  name: 'Conviction',
  element: null,
  level: 15,
  sources: [source('Infinity', 'id-infinity', 12), source('Bouclier', 'id-shield', 3)],
}
/** aura without an image: its name alone */
const UNKNOWN: MercenaryAura = {
  skill: 'Mystery',
  name: 'Aura mystère',
  element: null,
  level: 4,
  sources: [source('Casque', 'id-helm', 4)],
}

const panel = (auras: MercenaryAura[], selectedId: string | null = null) =>
  mount(MercenaryAuras, { props: { auras, selectedId } })
type W = ReturnType<typeof panel>
/** text shown, spaces collapsed */
const text = (w: W, selector: string) => w.get(selector).text().replace(/\s+/g, ' ')

describe('panel of the auras of the mercenary', () => {
  beforeEach(() => {
    store.status = { language: 'en' } as Status
  })

  it('shows a titled panel, one line per aura: icon, name and level, then the items that give it', () => {
    const w = panel([CONVICTION])
    expect(w.get('.panel > .panel-title').text()).toBe('Auras')
    const lines = w.findAll('.aura')
    expect(lines).toHaveLength(1)
    const img = lines[0].get('img.skill-icon')
    expect(img.attributes('src')).toBe(conviction)
    expect(img.attributes('alt')).toBe('Conviction')
    expect(text(w, '.aura-head')).toBe('Conviction lvl 15')
    expect(lines[0].findAll('.aura-sources button.link').map((b) => b.text())).toEqual(['Infinity', 'Bouclier'])
  })

  it('writes only the name of an aura without an image', () => {
    const w = panel([UNKNOWN])
    expect(w.find('img').exists()).toBe(false)
    expect(text(w, '.aura-head')).toBe('Aura mystère lvl 4')
  })

  it('one line per aura, in the order received', () => {
    const w = panel([CONVICTION, UNKNOWN])
    expect(w.findAll('.aura-head').map((h) => h.text().replace(/\s+/g, ' '))).toEqual([
      'Conviction lvl 15',
      'Aura mystère lvl 4',
    ])
  })

  it('nothing without an aura', () => {
    const w = panel([])
    expect(w.find('.panel').exists()).toBe(false)
    expect(w.text()).toBe('')
  })

  it('a click on an item emits pick with its id', async () => {
    const w = panel([CONVICTION])
    await w.findAll('.aura-sources button.link')[1].trigger('click')
    expect(w.emitted('pick')).toEqual([['id-shield']])
  })

  it('the icon is a button that emits select with the id of the aura', async () => {
    const w = panel([CONVICTION, UNKNOWN])
    const picks = w.findAll('.aura-head button.pick')
    expect(picks.map((b) => [b.attributes('type'), b.attributes('aria-pressed')])).toEqual([
      ['button', 'false'],
      ['button', 'false'],
    ])
    expect(picks[0].find('img.skill-icon').exists()).toBe(true)
    // without an image, its name is the button
    expect(picks[1].text()).toBe('Aura mystère')
    await picks[1].trigger('click')
    await picks[0].trigger('click')
    expect(w.emitted('select')).toEqual([['Mystery'], ['Conviction']])
  })

  it('marks the chosen aura; choosing it again emits select with null', async () => {
    const w = panel([CONVICTION, UNKNOWN], 'Conviction')
    expect(w.findAll('.aura').map((a) => a.classes('selected'))).toEqual([true, false])
    expect(w.findAll('button.pick').map((b) => b.attributes('aria-pressed'))).toEqual(['true', 'false'])
    await w.get('button.pick').trigger('click')
    expect(w.emitted('select')).toEqual([[null]])
  })

  it('in French', () => {
    store.status = { language: 'fr' } as Status
    const w = panel([CONVICTION])
    expect(w.get('.panel-title').text()).toBe('Auras')
    expect(text(w, '.aura-head')).toBe('Conviction niv. 15')
  })
})
