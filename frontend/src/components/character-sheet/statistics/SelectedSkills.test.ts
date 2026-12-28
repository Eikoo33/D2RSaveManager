/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../../api'
import { MIGHT, skillButton, SMITE } from '../../../selectedSkills.fixture'
import { store } from '../../../store'
import SelectedSkills from './SelectedSkills.vue'

const GROUPS = [{ name: null, skills: [SMITE] }]
const CARDS = [
  { key: 'first', side: 'Attack', skill: SMITE, button: skillButton(97), baseHint: 'Points', groups: GROUPS },
  { key: 'second', side: 'Aura', skill: MIGHT, button: skillButton(98), baseHint: 'Points', note: 'Always active.' },
]
const block = (back: string | null = null) => mount(SelectedSkills, { props: { cards: CARDS, back } })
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
    expect(cards(w)[0]!.props()).toMatchObject({ groups: GROUPS, baseHint: 'Points', button: skillButton(97) })
    expect(cards(w)[1]!.props('groups')).toBeUndefined()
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

  it('has a way back only when it receives its text', async () => {
    expect(block().find('.reset').exists()).toBe(false)
    const w = block('Back to the default skill')
    expect(w.get('.reset').text()).toBe('↺ Back to the default skill')
    await w.get('.reset').trigger('click')
    expect(w.emitted('reset')).toHaveLength(1)
    store.status = { language: 'fr' } as Status
    expect(block().get('.panel-title').text()).toBe('Compétences')
  })
})
