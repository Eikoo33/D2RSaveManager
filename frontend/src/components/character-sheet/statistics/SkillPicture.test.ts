/** @module-tag component */
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import smite from '../../../assets/skills/smite.png'
import SkillPicture from './SkillPicture.vue'

const picture = (icon: string) => mount(SkillPicture, { props: { icon, name: 'As received' } })

describe('SkillPicture', () => {
  it('shows the image of the skill, which its name is always beside', () => {
    const w = picture('smite')
    expect(w.get('img').attributes()).toMatchObject({ src: smite, alt: '' })
  })

  it.each(['attack', 'throw', 'lefthandthrow'])('draws a pictogram for %s, which has no image', (icon) => {
    const w = picture(icon)
    expect(w.find('img').exists()).toBe(false)
    expect(w.findAll('svg[aria-hidden="true"] path').length).toBeGreaterThan(1)
    expect(w.text()).toBe('')
  })

  it('draws the three pictograms apart', () => {
    const drawings = ['attack', 'throw', 'lefthandthrow'].map((icon) => picture(icon).html())
    expect(new Set(drawings).size).toBe(3)
  })

  it('writes the name of a skill that has neither', () => {
    const w = picture('unknown')
    expect(w.find('img, svg').exists()).toBe(false)
    expect(w.text()).toBe('As received')
  })
})
