/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { CharacterInfo, Status } from '../../api'
import { store } from '../../store'
import HardcoreBanner from '../common/owner/HardcoreBanner.vue'
import CharacterCard from './CharacterCard.vue'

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
    lastModified: 0,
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

const text = (s: string) => s.replace(/\s+/g, ' ').trim()

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '^Mule' } as Status
})

describe('character card', () => {
  it.each([
    ['en', 1, '1 item'],
    ['fr', 1, '1 objet'],
    ['fr', 0, '0 objet'],
    ['fr', 2, '2 objets'],
  ] as const)('agrees with the number of items in %s for %i', (language, n, said) => {
    store.status = { ...store.status!, language }
    const w = mount(CharacterCard, { props: { character: character({ itemCount: n }) } })
    expect(w.get('.items').text()).toBe(said)
    // plain text, not a badge
    expect(w.find('.badge').exists()).toBe(false)
  })

  it('shows the portrait, the name in the colour of the class, the class, the badges, the items and the date', () => {
    const w = mount(CharacterCard, {
      props: {
        character: character({ hardcore: true, dead: true, ladder: true, gameVersion: 3, lastModified: 1 }),
      },
    })
    const img = w.get('img.avatar')
    // the class is written next to it: a screen reader reads it once
    expect(img.attributes('alt')).toBe('')
    expect(img.attributes('title')).toBe('Amazon')
    expect(img.attributes('src')).toContain('amazon')
    // the bar on the left edge
    expect(w.get('.portrait').attributes('style')).toContain('border-color: #d9b04e')
    expect(w.get('.name').text()).toBe('Azula')
    expect(w.get('.name').attributes('style')).toContain('color: #d9b04e')
    expect(w.get('.class').text()).toBe('Amazon')
    // hardcore: the red banner of the top right corner replaces the badge; the death keeps its own
    expect(w.findAll('.tags .badge').map((b) => text(b.text()))).toEqual(['Dead', 'Ladder'])
    expect(w.get('article.card').classes()).toContain('hardcore')
    expect(w.findComponent(HardcoreBanner).exists()).toBe(true)
    expect(w.get('.items').text()).toBe('3 items')
    expect(w.get('.date').text()).not.toBe('')
    expect(w.find('.homonym').exists()).toBe(false)
  })

  it.each([
    ['en', 'lvl 90'],
    ['fr', 'niv. 90'],
  ] as const)('writes the level with its number in large, read after the name and the class (%s)', (language, level) => {
    store.status = { ...store.status!, language }
    const w = mount(CharacterCard, { props: { character: character() } })
    expect(w.get('.level').text()).toBe(level)
    expect(w.get('.level .number').text()).toBe('90')
    expect(text(w.text())).toMatch(new RegExp(`^Azula ?Amazon ?${level}`))
  })

  it('gives an unknown class the gold of its name for its bar', () => {
    const w = mount(CharacterCard, { props: { character: character({ classId: 9, className: '?' }) } })
    expect(w.get('.portrait').attributes('style')).toContain('border-color: var(--gold)')
    expect(w.get('.name').attributes('style')).toContain('color: var(--gold)')
  })

  it('has no hardcore banner for a softcore character', () => {
    const w = mount(CharacterCard, { props: { character: character({ dead: true }) } })
    expect(w.findComponent(HardcoreBanner).exists()).toBe(false)
    expect(w.get('article.card').classes()).not.toContain('hardcore')
    expect(w.find('.badge.dead').exists()).toBe(false)
  })

  it('marks a character present in other folders, after the partial badge', () => {
    const w = mount(CharacterCard, {
      props: { character: character({ error: 'boom', homonymFolders: ['', 'Mules'] }) },
    })
    expect(w.findAll('.tags .badge').map((b) => text(b.text()))).toEqual(['⚠ partial read', '⧉ 3 copies'])
    expect(w.get('.homonym').attributes('title')).toBe('Also in: Active characters, Mules')
  })

  it.each([
    ['Azula', []],
    ['Mule-OneHand', ['long']],
    ['MuleSocketVIII', ['longest']],
  ])('writes a long name smaller: %s', (name, steps) => {
    const w = mount(CharacterCard, { props: { character: character({ name }) } })
    expect(w.get('.name').classes().filter((c) => c.startsWith('long'))).toEqual(steps)
  })

  it('without an image of the class, shows the first two letters of the class name sent by the backend', () => {
    // class added to the game, not known by the front end yet
    const w = mount(CharacterCard, { props: { character: character({ classId: 8, className: 'Bard' }) } })
    expect(w.find('img').exists()).toBe(false)
    expect(w.get('div.avatar').text()).toBe('Ba')
  })

  it('shows “?” for an unknown class (named “?” by the backend) and marks a partial read', () => {
    const w = mount(CharacterCard, {
      props: { character: character({ classId: 9, className: '?', error: 'end of file' }) },
    })
    expect(w.find('img').exists()).toBe(false)
    expect(w.get('div.avatar').text()).toBe('?')
    expect(w.get('.badge.warn').attributes('title')).toBe('end of file')
    expect(w.get('.date').text()).toBe('')
  })

  it('a mule has its badge, followed by the content of the slot (free room)', () => {
    const w = mount(CharacterCard, {
      props: { character: character({ name: 'MuleA' }) },
      slots: { default: '<span class="badge space">2 free spots</span>' },
    })
    expect(w.findAll('.tags .badge').map((b) => text(b.text()))).toEqual(['Mule', '2 free spots'])
  })

  it('reflects the selection', () => {
    const w = mount(CharacterCard, { props: { character: character(), selected: true } })
    expect(w.classes()).toEqual(expect.arrayContaining(['card', 'selected']))
    expect((w.get('input[type="checkbox"]').element as HTMLInputElement).checked).toBe(true)
  })

  it('has a checkbox on hover and can be dragged; emits the click, the tick and the drag', async () => {
    const w = mount(CharacterCard, { props: { character: character() } })
    expect(w.classes()).toContain('hover-check-host')
    expect(w.classes()).not.toContain('selected')
    expect(w.attributes('draggable')).toBe('true')
    expect(w.get('label.check').classes()).toContain('hover-check')
    expect((w.get('input[type="checkbox"]').element as HTMLInputElement).checked).toBe(false)

    await w.get('input[type="checkbox"]').trigger('click', { shiftKey: true })
    expect(w.emitted('toggle')).toHaveLength(1)
    expect((w.emitted('toggle')![0][0] as MouseEvent).shiftKey).toBe(true)
    // the checkbox does not count as a click on the card
    expect(w.emitted('click')).toBeUndefined()

    await w.trigger('click', { ctrlKey: true })
    expect((w.emitted('click')![0][0] as MouseEvent).ctrlKey).toBe(true)

    await w.trigger('dragstart')
    expect(w.emitted('dragstart')![0][0]).toBeInstanceOf(Event)
  })
})
