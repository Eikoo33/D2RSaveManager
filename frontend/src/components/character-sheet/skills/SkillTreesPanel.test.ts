/** @module-tag component */
import { mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import type { ItemSkillLine, SkillCell, SkillTrees, SourceLine, Status } from '../../../api'
import { stubResizeObserver } from '../../../resizeObserver.fixture'
import { store } from '../../../store'
import fireBall from '../../../assets/skills/fireball.png'
import SkillTreesPanel from './SkillTreesPanel.vue'

type W = VueWrapper<InstanceType<typeof SkillTreesPanel>>

const base = (value: number): SourceLine => ({ kind: 'base', name: null, pieces: null, itemId: null, value })
const item = (name: string, value: number): SourceLine => ({ kind: 'item', name, pieces: null, itemId: null, value })

/** skill of a tree; `over` replaces the given fields */
const cell = (over: Partial<SkillCell> = {}): SkillCell => ({
  id: 36,
  name: 'Fire Bolt',
  icon: 'nosuchskill',
  row: 1,
  column: 2,
  requiredLevel: 1,
  requires: [],
  base: 0,
  levels: [0, 0],
  sources: [[], []],
  element: null,
  ...over,
})

const FIRE_BOLT = cell({ base: 20, levels: [20, 20], sources: [[base(20)], [base(20)]] })
const FIRE_BALL = cell({
  id: 47,
  name: 'Fire Ball',
  icon: 'fireball',
  row: 3,
  column: 2,
  requiredLevel: 12,
  requires: [36],
  base: 20,
  levels: [23, 21],
  sources: [
    [base(20), item('Harlequin Crest', 2), item('Spirit', 1)],
    [base(20), item('Harlequin Crest', 1)],
  ],
})
const WARMTH = cell({ id: 37, name: 'Warmth', row: 2, column: 3, requiredLevel: 6 })
const METEOR = cell({ id: 56, name: 'Meteor', row: 5, column: 3, requiredLevel: 24, requires: [47, 37] })
const TELEPORT: ItemSkillLine = {
  id: 54,
  name: 'Teleport',
  icon: 'teleport',
  aura: false,
  levels: [1, 0],
  sources: [[item('Enigma', 1)], []],
  element: null,
}

const SKILLS: SkillTrees = {
  trees: [
    { name: 'Fire Spells', skills: [FIRE_BOLT, WARMTH, FIRE_BALL, METEOR] },
    { name: 'Lightning Spells', skills: [cell({ id: 38, name: 'Charged Bolt' })] },
    { name: 'Cold Spells', skills: [cell({ id: 39, name: 'Ice Bolt' })] },
  ],
  itemSkills: [],
  bonuses: [[], []],
}

const panel = (skills: SkillTrees = SKILLS, weaponSet = 0, selectedId: string | null = null): W =>
  mount(SkillTreesPanel, { props: { skills, weaponSet, selectedId } })
/** cell of the named skill (written name, or alternative text of its icon) */
const skill = (w: W, name: string) =>
  w.findAll('.skill').find((c) => c.text().includes(name) || c.find(`img[alt="${name}"]`).exists())!

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('skill trees', () => {
  it('shows the three trees side by side, each titled with its name', () => {
    const w = panel()
    expect(w.findAll('.tree .panel-title').map((t) => t.text())).toEqual([
      'Fire Spells',
      'Lightning Spells',
      'Cold Spells',
    ])
  })

  it('puts each skill on its row and in its column', () => {
    const w = panel()
    expect(skill(w, 'Fire Ball').attributes('style')).toContain('grid-area: 3 / 2')
    expect(skill(w, 'Warmth').attributes('style')).toContain('grid-area: 2 / 3')
  })

  it('shows the icon of the skill, its name in a tooltip; its written name without an image', () => {
    const w = panel()
    const icon = skill(w, 'Fire Ball').get('img.skill-icon')
    expect(icon.attributes()).toMatchObject({ src: fireBall, alt: 'Fire Ball', title: 'Fire Ball' })
    expect(skill(w, 'Fire Bolt').find('img').exists()).toBe(false)
    expect(skill(w, 'Fire Bolt').get('.skill-icon.no-image').text()).toBe('Fire Bolt')
  })

  it('writes the name of each skill under its icon and its level', () => {
    const w = panel()
    expect(w.findAll('.tree')[0].findAll('.skill .name').map((n) => n.text())).toEqual([
      'Fire Bolt',
      'Warmth',
      'Fire Ball',
      'Meteor',
    ])
    expect([...skill(w, 'Fire Ball').element.children].map((c) => c.classList[0])).toEqual(['pick', 'level', 'name'])
  })

  describe('arrows', () => {
    const arrowsOf = (w: W, tree = 0) =>
      w.findAll('.tree')[tree].findAll('.arrow').map((a) => a.attributes('points')!.split(/[ ,]/).map(Number))
    /** gives the grid of the first tree and its names a place on the screen, then says that its size has changed */
    function drawn(w: W, resized: (el: Element) => void, zoom = 1) {
      const svg = w.get('.tree svg.arrows').element
      const box = (left: number, top: number, width: number, height: number) =>
        new DOMRect(left * zoom, top * zoom, width * zoom, height * zoom)
      Object.defineProperty(svg, 'currentCSSZoom', { value: zoom, configurable: true })
      // columns of 80 px, rows of 100 px; each name starts at 46 px in its cell, on one line, on two for Fire Ball
      svg.getBoundingClientRect = () => box(500, 300, 240, 600)
      w.findAll('.tree')[0].findAll('.skill .name').forEach((name, i) => {
        const top = [0, 100, 200, 400][i] + 46
        name.element.getBoundingClientRect = () => box(500, 300 + top, 60, i === 2 ? 24 : 12)
      })
      resized(svg)
      return nextTick()
    }
    let observer: ReturnType<typeof stubResizeObserver>
    beforeEach(() => {
      observer = stubResizeObserver()
    })
    afterEach(() => {
      vi.unstubAllGlobals()
    })

    it('go from under the name of each prerequisite to the edge of the icon of the skill', async () => {
      const w = panel()
      await drawn(w, observer.resized)
      const arrows = arrowsOf(w)
      // the centre of an icon of 40 px is 24 px under the top of its row; the name of Fire Bolt ends at 58 px, the
      // arrow starts 2 px lower
      expect(arrows[0]).toEqual([120, 60, 120, 204])
      // Meteor, one column further and two rows lower: from under the two lines of Fire Ball down to 10 px above the
      // row of Meteor, then to the edge of its icon: clear of a skill between the two and of the one beside Meteor
      expect(arrows[1]).toEqual([120, 272, 120, 390, 180, 415.5])
      expect(arrows[2]).toEqual([200, 160, 200, 404])
      expect(arrowsOf(w, 1)).toHaveLength(0)
    })

    it('go straight to a skill of the next row in another column', async () => {
      const blaze = { ...WARMTH, requires: [36] }
      const w = panel({ ...SKILLS, trees: [{ name: 'Fire Spells', skills: [FIRE_BOLT, blaze, FIRE_BALL, METEOR] }] })
      await drawn(w, observer.resized)
      const [x1, y1, x2, y2] = arrowsOf(w)[0]
      expect([x1, y1]).toEqual([120, 60])
      // aimed at the centre of the icon (200, 124), stopped 20 px before it
      expect(x2).toBe(180)
      expect(y2).toBe(108)
    })

    it('go from icon to icon between two skills of the same row', async () => {
      const goatman = cell({ id: 60, name: 'Summon Goatman', row: 1, column: 1 })
      const mastery = cell({ id: 61, name: 'Demonic Mastery', row: 1, column: 2, requires: [60] })
      const w = panel({ ...SKILLS, trees: [{ name: 'Demon', skills: [goatman, mastery] }, ...SKILLS.trees.slice(1)] })
      await drawn(w, observer.resized)
      expect(arrowsOf(w)).toEqual([[40, 24, 100, 24]])
    })

    it('leave out a prerequisite missing from the tree, without a message; the rest shows', async () => {
      // Demonic Mastery requires Summon Goatman (in the tree) and a skill 99 that is not in it
      const goatman = cell({ id: 60, name: 'Summon Goatman', row: 1, column: 1 })
      const mastery = cell({ id: 61, name: 'Demonic Mastery', row: 1, column: 2, requires: [60, 99] })
      const w = panel({ ...SKILLS, trees: [{ name: 'Demon', skills: [goatman, mastery] }, ...SKILLS.trees.slice(1)] })
      expect(w.findAll('.tree .panel-title').map((t) => t.text())).toEqual(['Demon', 'Lightning Spells', 'Cold Spells'])
      expect(skill(w, 'Summon Goatman').exists()).toBe(true)
      expect(skill(w, 'Demonic Mastery').exists()).toBe(true)
      await drawn(w, observer.resized)
      expect(arrowsOf(w)).toEqual([[40, 24, 100, 24]])
    })

    it('are placed as soon as the tab opens, before any change of size', async () => {
      const rect = vi.spyOn(Element.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 240, 600))
      const w = panel()
      await nextTick()
      expect(arrowsOf(w)[0][0]).toBe(120)
      rect.mockRestore()
    })

    it('are the same on a zoomed page', async () => {
      const w = panel()
      await drawn(w, observer.resized, 1.45)
      expect(arrowsOf(w)[0].map(Math.round)).toEqual([120, 60, 120, 204])
    })

    it('follow the names of another language', async () => {
      const w = panel()
      await drawn(w, observer.resized)
      w.get('.tree .skill .name').element.getBoundingClientRect = () => new DOMRect(500, 346, 60, 36)
      const trees = [{ ...SKILLS.trees[0], name: 'Sorts de feu' }, ...SKILLS.trees.slice(1)]
      await w.setProps({ skills: { ...SKILLS, trees } })
      await nextTick()
      expect(arrowsOf(w)[0]).toEqual([120, 84, 120, 204])
    })

    it('stop following the size of the grid once the tab is closed', () => {
      const w = panel()
      const svg = w.get('.tree svg.arrows').element
      expect(observer.isObserved(svg)).toBe(true)
      w.unmount()
      expect(observer.isObserved(svg)).toBe(false)
    })
  })

  it('greys the arrow (line and head) to a skill without a point, even raised by the items', async () => {
    // Meteor: no point spent, level 1 from the items with both weapon sets; Fire Ball: 20 points
    const meteor = cell({ ...METEOR, requires: [36], levels: [1, 1] })
    const trees = [{ name: 'Fire Spells', skills: [FIRE_BOLT, FIRE_BALL, meteor] }, ...SKILLS.trees.slice(1)]
    const w = panel({ ...SKILLS, trees })
    const arrows = () => w.findAll('.tree')[0].findAll('.arrow')
    for (const weaponSet of [0, 1]) {
      await w.setProps({ weaponSet })
      const [toFireBall, toMeteor] = arrows()
      expect(toFireBall.classes()).not.toContain('inactive')
      expect(toFireBall.attributes('marker-end')).toBe('url(#skill-arrow-0)')
      expect(toMeteor.classes()).toContain('inactive')
      expect(toMeteor.attributes('marker-end')).toBe('url(#skill-arrow-0-inactive)')
    }
    expect(w.find('marker#skill-arrow-0-inactive').exists()).toBe(true)
  })

  it('writes no level for a skill without a point nor a bonus, dimmed as in the game', () => {
    const w = panel()
    expect(skill(w, 'Warmth').find('.level').exists()).toBe(false)
    expect(skill(w, 'Warmth').classes()).toContain('unlearned')
    expect(skill(w, 'Fire Bolt').classes()).not.toContain('unlearned')
  })

  it('writes the level in the colour of the text when the items do not raise it, in blue otherwise', () => {
    const w = panel()
    const bolt = skill(w, 'Fire Bolt').get('.level')
    expect(bolt.text()).toBe('20')
    expect(bolt.classes()).not.toContain('raised')
    const ball = skill(w, 'Fire Ball').get('.level')
    expect(ball.text()).toBe('23')
    expect(ball.classes()).toContain('raised')
  })

  it('marks a skill whose level comes from the items only: dashed square, half-dimmed icon', async () => {
    // Meteor: no point spent, level 1 from the items with weapon set I, 0 with set II
    const meteor = cell({ ...METEOR, levels: [1, 0], sources: [[item('Spirit', 1)], []] })
    const trees = [{ name: 'Fire Spells', skills: [FIRE_BOLT, WARMTH, FIRE_BALL, meteor] }, ...SKILLS.trees.slice(1)]
    const w = panel({ ...SKILLS, trees })
    expect(skill(w, 'Meteor').classes()).toContain('from-items')
    expect(skill(w, 'Meteor').classes()).not.toContain('unlearned')
    expect(skill(w, 'Meteor').get('.level').classes()).toContain('raised')
    for (const name of ['Fire Bolt', 'Fire Ball', 'Warmth']) {
      expect(skill(w, name).classes()).not.toContain('from-items')
    }
    await w.setProps({ weaponSet: 1 })
    expect(skill(w, 'Meteor').classes()).not.toContain('from-items')
    expect(skill(w, 'Meteor').classes()).toContain('unlearned')
  })

  it('follows the weapon set shown', () => {
    const w = panel(SKILLS, 1)
    expect(skill(w, 'Fire Ball').get('.level').text()).toBe('21')
  })

  it('leaves the choice of the weapon set to the sheet', () => {
    expect(panel().findComponent({ name: 'ViewSelector' }).exists()).toBe(false)
  })

  describe('composition of a level, under the pointer', () => {
    const composition = (w: W) => w.findComponent({ name: 'StatSources' })

    it('shows the composition of the level for the weapon set shown, until the pointer leaves', async () => {
      const w = panel(SKILLS, 1)
      const level = skill(w, 'Fire Ball').get('.level')
      expect(composition(w).exists()).toBe(false)
      await level.trigger('mouseenter')
      expect(composition(w).props()).toMatchObject({ lines: FIRE_BALL.sources[1], total: 21 })
      await w.setProps({ weaponSet: 0 })
      expect(composition(w).props()).toMatchObject({ lines: FIRE_BALL.sources[0], total: 23 })
      await level.trigger('mouseleave')
      expect(composition(w).exists()).toBe(false)
    })

    it('shows the one of a skill given by the items and of an aura of the same id, each on its own', async () => {
      const aura: ItemSkillLine = { ...TELEPORT, aura: true, levels: [3, 0], sources: [[item('Faith', 3)], []] }
      const w = panel({ ...SKILLS, itemSkills: [TELEPORT, aura] })
      for (const [i, s] of [TELEPORT, aura].entries()) {
        const level = w.findAll('.item-skill .level')[i]
        await level.trigger('mouseenter')
        expect(w.findAllComponents({ name: 'StatSources' })).toHaveLength(1)
        expect(composition(w).props()).toMatchObject({ lines: s.sources[0], total: s.levels[0] })
        await level.trigger('mouseleave')
      }
    })
  })
})

describe('choice of a skill, detailed in the right column', () => {
  it('makes the icon a button: a click sends the skill chosen, even without a level', async () => {
    const w = panel()
    const button = skill(w, 'Fire Ball').get('button.pick')
    expect(button.attributes('type')).toBe('button')
    await button.trigger('click')
    await skill(w, 'Warmth').get('button.pick').trigger('click')
    expect(w.emitted('select')).toEqual([['tree-47'], ['tree-37']])
  })

  it('chooses the skill by its level too, on the corner of the icon', async () => {
    const w = panel({ ...SKILLS, itemSkills: [TELEPORT] })
    await skill(w, 'Fire Ball').get('.level').trigger('click')
    await w.get('.item-skill .level').trigger('click')
    expect(w.emitted('select')).toEqual([['tree-47'], ['item-54']])
  })

  it('marks the skill chosen; choosing it again sends null', async () => {
    const w = panel(SKILLS, 0, 'tree-47')
    const pressed = (name: string) => skill(w, name).get('button.pick').attributes('aria-pressed')
    expect(skill(w, 'Fire Ball').classes()).toContain('selected')
    expect(skill(w, 'Fire Bolt').classes()).not.toContain('selected')
    expect([pressed('Fire Ball'), pressed('Fire Bolt')]).toEqual(['true', 'false'])
    await skill(w, 'Fire Ball').get('button.pick').trigger('click')
    expect(w.emitted('select')).toEqual([[null]])
  })

  it('chooses a skill of the items by its icon too', async () => {
    const w = panel({ ...SKILLS, itemSkills: [TELEPORT] }, 0, 'item-54')
    const teleport = w.get('.item-skill')
    expect(teleport.classes()).toContain('selected')
    expect(teleport.get('button.pick').attributes('aria-pressed')).toBe('true')
    await teleport.get('button.pick').trigger('click')
    expect(w.emitted('select')).toEqual([[null]])
  })
})

describe('skills of the items', () => {
  const WITH_ITEMS = { ...SKILLS, itemSkills: [TELEPORT] }
  const list = (w: W) => w.get('.item-skills')

  it('shows no frame without a skill given by the items outside the class', () => {
    expect(panel().find('.item-skills').exists()).toBe(false)
  })

  it('shows them in a frame under the trees, in their block, titled like a tree', () => {
    const w = panel(WITH_ITEMS)
    const block = w.get('.trees-block')
    expect([...block.element.children].map((c) => c.classList[0])).toEqual(['trees', 'item-skills'])
    expect(list(w).classes()).toContain('panel')
    expect(list(w).get('.panel-title').text()).toBe('Skills from items')
  })

  it('shows each one as in a tree: icon, blue level in the dashed square, then its name', () => {
    const teleport = list(panel(WITH_ITEMS)).get('.skill.item-skill')
    expect([...teleport.element.children].map((c) => c.classList[0])).toEqual(['pick', 'level', 'name'])
    expect(teleport.classes()).toContain('from-items')
    expect(teleport.get('.level').text()).toBe('1')
    expect(teleport.get('.level').classes()).toContain('raised')
    expect(teleport.get('.name').text()).toBe('Teleport')
  })

  it('shows its icon, with its name in a tooltip', () => {
    const w = panel({ ...SKILLS, itemSkills: [{ ...TELEPORT, icon: 'fireball', name: 'Fire Ball' }] })
    expect(list(w).get('img.skill-icon').attributes()).toMatchObject({ src: fireBall, alt: 'Fire Ball' })
    const unknown = { ...TELEPORT, icon: 'nosuchskill' }
    expect(panel({ ...SKILLS, itemSkills: [unknown] }).find('.item-skills img').exists()).toBe(false)
  })

  it('shows only those with a level for the weapon set shown; no frame when none has one', async () => {
    const revive: ItemSkillLine = { ...TELEPORT, id: 95, name: 'Revive', levels: [0, 3], sources: [[], []] }
    const w = panel({ ...SKILLS, itemSkills: [TELEPORT, revive] })
    expect(list(w).findAll('.item-skill .name').map((n) => n.text())).toEqual(['Teleport'])
    await w.setProps({ weaponSet: 1 })
    expect(list(w).findAll('.item-skill .name').map((n) => n.text())).toEqual(['Revive'])
    expect(list(w).get('.level').text()).toBe('3')
    await w.setProps({ skills: WITH_ITEMS })
    expect(w.find('.item-skills').exists()).toBe(false)
    await w.setProps({ weaponSet: 0 })
    expect(list(w).findAll('.item-skill .name').map((n) => n.text())).toEqual(['Teleport'])
  })

  it('in French', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    expect(list(panel(WITH_ITEMS)).get('.panel-title').text()).toBe('Compétences des objets')
  })

  describe('aura of an item', () => {
    const AURA: ItemSkillLine = { ...TELEPORT, aura: true, levels: [3, 0], sources: [[item('Faith', 3)], []] }
    const BOTH = { ...SKILLS, itemSkills: [TELEPORT, AURA] }
    const cells = (w: W) => list(w).findAll('.item-skill')

    it('shows it after the skill of the same id, with its level and the mention “Aura” under its name', () => {
      const [skill, aura] = cells(panel(BOTH))
      expect(skill.find('.aura').exists()).toBe(false)
      expect(aura.classes()).toContain('item-aura')
      expect([...aura.element.children].map((c) => c.classList[0])).toEqual(['pick', 'level', 'name', 'aura'])
      expect(aura.get('.level').text()).toBe('3')
      expect(aura.get('.aura').text()).toBe('Aura')
    })

    it('chooses it apart from the skill of the same id', async () => {
      const w = panel(BOTH, 0, 'aura-54')
      expect(cells(w).map((c) => c.classes().includes('selected'))).toEqual([false, true])
      await cells(w)[0].get('button.pick').trigger('click')
      await cells(w)[1].get('button.pick').trigger('click')
      expect(w.emitted('select')).toEqual([['item-54'], [null]])
    })

    it('writes the mention in the language of the interface', () => {
      store.status = { language: 'fr', itemLanguage: 'en' } as Status
      expect(cells(panel(BOTH))[1].get('.aura').text()).toBe('Aura')
    })
  })

  it('titles the skills of the items in the language of the items', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    const w = panel(WITH_ITEMS)
    expect(list(w).get('.panel-title').text()).toBe('Skills from items')
  })
})
