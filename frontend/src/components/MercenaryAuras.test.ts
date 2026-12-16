import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { MercenaryAura, Status } from '../api'
import { store } from '../store'
import conviction from '../assets/skills/conviction.png'
import MercenaryAuras from './MercenaryAuras.vue'

/** ligne de composition d'une aura : un objet du mercenaire et le niveau qu'il donne */
const source = (name: string, itemId: string, value: number) => ({
  kind: 'item' as const,
  name,
  pieces: null,
  itemId,
  value,
})

/** Conviction 12 + 3 : deux objets donnent la même aura, leurs niveaux s'additionnent */
const CONVICTION: MercenaryAura = {
  skill: 'Conviction',
  name: 'Conviction',
  level: 15,
  sources: [source('Infinity', 'id-infinity', 12), source('Bouclier', 'id-shield', 3)],
}
/** aura sans image : son nom seul */
const UNKNOWN: MercenaryAura = {
  skill: 'Mystery',
  name: 'Aura mystère',
  level: 4,
  sources: [source('Casque', 'id-helm', 4)],
}

const panel = (auras: MercenaryAura[]) => mount(MercenaryAuras, { props: { auras } })
type W = ReturnType<typeof panel>
/** texte affiché, espaces regroupés */
const text = (w: W, selector: string) => w.get(selector).text().replace(/\s+/g, ' ')

describe('panneau des auras du mercenaire', () => {
  beforeEach(() => {
    store.status = { language: 'en' } as Status
  })

  it('montre un panneau titré, une ligne par aura : icône, nom et niveau, puis les objets qui la donnent', () => {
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

  it('écrit seulement le nom de l’aura sans image', () => {
    const w = panel([UNKNOWN])
    expect(w.find('img').exists()).toBe(false)
    expect(text(w, '.aura-head')).toBe('Aura mystère lvl 4')
  })

  it('une ligne par aura, dans l’ordre reçu', () => {
    const w = panel([CONVICTION, UNKNOWN])
    expect(w.findAll('.aura-head').map((h) => h.text().replace(/\s+/g, ' '))).toEqual([
      'Conviction lvl 15',
      'Aura mystère lvl 4',
    ])
  })

  it('rien sans aura', () => {
    const w = panel([])
    expect(w.find('.panel').exists()).toBe(false)
    expect(w.text()).toBe('')
  })

  it('un clic sur un objet émet pick avec son identifiant', async () => {
    const w = panel([CONVICTION])
    await w.findAll('.aura-sources button.link')[1].trigger('click')
    expect(w.emitted('pick')).toEqual([['id-shield']])
  })

  it('en français', () => {
    store.status = { language: 'fr' } as Status
    const w = panel([CONVICTION])
    expect(w.get('.panel-title').text()).toBe('Auras')
    expect(text(w, '.aura-head')).toBe('Conviction niv. 15')
  })
})
