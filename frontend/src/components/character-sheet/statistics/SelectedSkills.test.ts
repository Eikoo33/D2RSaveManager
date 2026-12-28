/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../../api'
import { MIGHT, skillButton, SMITE } from '../../../selectedSkills.fixture'
import { store } from '../../../store'
import SelectedSkills from './SelectedSkills.vue'

const CARDS = [
  { key: 'first', side: 'Attack', skill: SMITE, button: skillButton(97), options: [SMITE] },
  { key: 'second', side: 'Aura', skill: MIGHT, button: skillButton(98), options: [MIGHT], note: 'Always active.' },
]
const block = (changed = false) =>
  mount(SelectedSkills, { props: { cards: CARDS, trees: ['Combat Skills'], changed } })
type W = ReturnType<typeof block>
const cards = (w: W) => w.findAllComponents({ name: 'SelectedSkillCard' })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('SelectedSkills', () => {
  it('draws the cards received, under its title', () => {
    const w = block()
    expect(w.get('.panel-title').text()).toBe('Skills')
    expect(cards(w).map((c) => [c.props('side'), c.props('skill').name, c.props('note')])).toEqual([
      ['Attack', 'Smite', undefined],
      ['Aura', 'Might', 'Always active.'],
    ])
    expect(cards(w)[0]!.props()).toMatchObject({ options: [SMITE], trees: ['Combat Skills'], button: skillButton(97) })
  })

  it('tells which card a skill was chosen on, and passes the other choices on', () => {
    const w = block()
    const card = cards(w)[1]!
    card.vm.$emit('choose', 0)
    card.vm.$emit('shape', 'werebear')
    card.vm.$emit('holyShield', true)
    card.vm.$emit('pick', 'grief')
    expect(w.emitted()).toMatchObject({
      choose: [['second', 0]],
      shape: [['werebear']],
      holyShield: [[true]],
      pick: [['grief']],
    })
  })

  it('has the way back to the skills of the game only when a skill was changed', async () => {
    expect(block().find('.reset').exists()).toBe(false)
    const w = block(true)
    expect(w.get('.reset').text()).toBe('↺ Back to the skills of the game')
    await w.get('.reset').trigger('click')
    expect(w.emitted('reset')).toHaveLength(1)
    store.status = { language: 'fr' } as Status
    expect(block(true).get('.reset').text()).toBe('↺ Reprendre celles du jeu')
    expect(block().get('.panel-title').text()).toBe('Compétences')
  })
})
