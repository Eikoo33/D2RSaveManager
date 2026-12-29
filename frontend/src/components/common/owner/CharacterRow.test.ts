/** @module-tag component */
import { mount, type VueWrapper } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { CharacterInfo, Status } from '../../../api'
import { store } from '../../../store'
import CharacterRow from './CharacterRow.vue'

function character(over: Partial<CharacterInfo> = {}): CharacterInfo {
  return {
    id: '/Azula',
    name: 'Azula',
    folder: '',
    archived: false,
    classId: 0,
    className: 'Amazon',
    level: 90,
    hardcore: false,
    dead: false,
    ladder: false,
    gameVersion: 2,
    gameVersionLabel: 'LoD',
    gameKind: 'expansion',
    saveVersion: 99,
    lastModified: 1,
    gold: 0,
    stashGold: 0,
    itemCount: 3,
    files: [],
    error: null,
    hasMercenary: false,
    hasCube: false,
    homonymFolders: [],
    ...over,
  }
}

/** text of the first line of the row, then the ones of the second line, from left to right */
const texts = (w: VueWrapper) =>
  [w.get('.name').element, ...w.get('.second').element.children].map((e) => e.textContent!.trim())
const row = (over: Partial<CharacterInfo> = {}) => mount(CharacterRow, { props: { character: character(over) } })

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '^Mule' } as Status
})

describe('row of a character', () => {
  it('writes the name in the colour of the class, then the class and the level under it, next to the portrait', () => {
    const w = row()
    expect(texts(w)).toEqual(['Azula', 'Amazon · lvl 90'])
    expect(w.get('.name').attributes('style')).toContain('color: #d9b04e')
    expect(w.get('.name').attributes('title')).toBe('Azula')
    expect(w.get('.class').attributes('title')).toBe('Amazon')
    const portrait = w.get('img.portrait')
    expect(portrait.attributes('src')).toContain('amazon')
    expect(portrait.attributes('style')).toContain('border-color: #d9b04e')
    // the class is written next to it
    expect(portrait.attributes('alt')).toBe('')
    expect(portrait.attributes('title')).toBe('Amazon')
    expect(portrait.attributes('draggable')).toBe('false')
  })

  it.each([
    ['Azula', []],
    ['Mule-OneHand', ['long']],
    ['MuleSocketVIII', ['longest']],
  ])('writes a long name smaller: %s', (name, steps) => {
    const w = row({ name })
    expect(w.get('.name').classes().filter((c) => c.startsWith('long'))).toEqual(steps)
  })

  it('without an image of the class, shows the first two letters of its name', () => {
    const w = row({ classId: 8, className: 'Bard' })
    expect(w.find('img').exists()).toBe(false)
    expect(w.get('.portrait').text()).toBe('Ba')
    expect(w.get('.portrait').attributes('aria-hidden')).toBe('true')
    // the bar of an unknown class is in gold, like its name
    expect(w.get('.portrait').attributes('style')).toContain('border-color: var(--gold)')
  })

  it('leaves out the mule, Ladder, RotW and hardcore marks, the number of items and the date', () => {
    const w = row({ name: 'MuleA', ladder: true, gameVersion: 3, hardcore: true })
    expect(texts(w)).toEqual(['MuleA', 'Amazon · lvl 90'])
    expect(w.findAll('.badge, .hc-banner')).toHaveLength(0)
  })

  it('marks a dead character, a partial read and the namesakes by a sign explained in its tooltip', () => {
    const w = row({ hardcore: true, dead: true, error: 'unexpected end', homonymFolders: ['', 'Mules'] })
    const marks = w.findAll('.badge')
    expect(marks.map((m) => [m.text(), m.attributes('title')])).toEqual([
      ['☠', 'Dead'],
      ['⚠', '⚠ Partial read: unexpected end'],
      ['⧉', 'Also in: Active characters, Mules'],
    ])
    expect(marks.map((m) => m.attributes('role'))).toEqual(['img', 'img', 'img'])
    expect(marks.map((m) => m.attributes('aria-label'))).toEqual([
      'Dead',
      '⚠ Partial read: unexpected end',
      '3 copies. Also in: Active characters, Mules',
    ])
  })

  it('marks a death in hardcore only, like the card', () => {
    expect(row({ dead: true }).find('.badge').exists()).toBe(false)
  })

  it('puts the content given by its parent after the marks', () => {
    const w = mount(CharacterRow, {
      props: { character: character({ error: 'unexpected end' }) },
      slots: { default: '<span>5</span>' },
    })
    expect(texts(w)).toEqual(['Azula', 'Amazon · lvl 90', '⚠', '5'])
  })

  it('shows its checkbox on hover, ticked with the selection, and marks the open sheet', async () => {
    const w = row()
    const ticked = () => (w.get('input[type="checkbox"]').element as HTMLInputElement).checked
    expect(w.classes()).toContain('hover-check-host')
    expect(w.get('label.check').classes()).toContain('hover-check')
    expect(ticked()).toBe(false)
    expect(w.classes()).not.toContain('selected')
    expect(w.classes()).not.toContain('open')

    await w.setProps({ selected: true, open: true })
    expect(ticked()).toBe(true)
    expect(w.classes()).toEqual(expect.arrayContaining(['selected', 'open']))
  })

  it('tells its parent the click, the tick and the drag; the checkbox is not a click on the row', async () => {
    const w = row()
    await w.get('input[type="checkbox"]').trigger('click', { shiftKey: true })
    expect((w.emitted('toggle')![0][0] as MouseEvent).shiftKey).toBe(true)
    expect(w.emitted('click')).toBeUndefined()

    await w.trigger('click', { ctrlKey: true })
    expect((w.emitted('click')![0][0] as MouseEvent).ctrlKey).toBe(true)

    expect(w.attributes('draggable')).toBe('true')
    await w.trigger('dragstart')
    expect(w.emitted('dragstart')![0][0]).toBeInstanceOf(Event)
  })
})
