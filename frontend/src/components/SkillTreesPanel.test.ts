import { mount, type VueWrapper } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemSkillLine, SkillCell, SkillTrees, SourceLine, Status } from '../api'
import { store } from '../store'
import fireBall from '../assets/skills/fireball.png'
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
  itemSkills: [],  bonuses: [[], []],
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

  it('gives the grid 6 rows of 84 px, enough for the arrow to the next row to show', () => {
    const grid = panel().get('.tree .grid')
    expect(grid.attributes('style')).toContain('height: 504px')
    expect(grid.attributes('style')).toContain('--row: 84px')
    expect(grid.get('svg.arrows').attributes('height')).toBe('504')
  })

  it('draws an arrow from the centre of the icon of each prerequisite to the edge of the icon of the skill', () => {
    const w = panel()
    const arrows = w.findAll('.tree')[0].findAll('line.arrow').map((l) => {
      const a = l.attributes()
      return [a.x1, a.y1, a.x2, a.y2].map(Number)
    })
    // columns of 64 px (centre at 32 + 64 × (column - 1)), rows of 84 px, icon of 40 px at 4 px from the top: the
    // centre of an icon is at 24 + 84 × (row - 1); the head stops where the line enters the icon
    expect(arrows[0]).toEqual([96, 24, 96, 172])
    expect(arrows[1].slice(0, 3)).toEqual([96, 192, 160 - (64 * 20) / 168])
    expect(arrows[1][3]).toBe(340)
    expect(arrows[2]).toEqual([160, 108, 160, 340])
    expect(w.findAll('.tree')[1].findAll('line.arrow')).toHaveLength(0)
  })

  it('greys the arrow (line and head) to a skill without a point, even raised by the items', async () => {
    // Meteor: no point spent, level 1 from the items with both weapon sets; Fire Ball: 20 points
    const meteor = cell({ ...METEOR, requires: [36], levels: [1, 1] })
    const trees = [{ name: 'Fire Spells', skills: [FIRE_BOLT, FIRE_BALL, meteor] }, ...SKILLS.trees.slice(1)]
    const w = panel({ ...SKILLS, trees })
    const arrows = () => w.findAll('.tree')[0].findAll('line.arrow')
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

  it('draws a horizontal arrow to a skill of the same row', () => {
    const goatman = cell({ id: 60, name: 'Summon Goatman', row: 1, column: 1 })
    const mastery = cell({ id: 61, name: 'Demonic Mastery', row: 1, column: 2, requires: [60] })
    const w = panel({ ...SKILLS, trees: [{ name: 'Demon', skills: [goatman, mastery] }, ...SKILLS.trees.slice(1)] })
    const a = w.get('.tree line.arrow').attributes()
    expect([a.x1, a.y1, a.x2, a.y2].map(Number)).toEqual([32, 24, 76, 24])
  })

  it('leaves out the arrow of a prerequisite missing from the tree, without a message; the rest shows', () => {
    // Demonic Mastery requires Summon Goatman (in the tree) and a skill 99 that is not in it
    const goatman = cell({ id: 60, name: 'Summon Goatman', row: 1, column: 1 })
    const mastery = cell({ id: 61, name: 'Demonic Mastery', row: 1, column: 2, requires: [60, 99] })
    const w = panel({ ...SKILLS, trees: [{ name: 'Demon', skills: [goatman, mastery] }, ...SKILLS.trees.slice(1)] })
    expect(w.findAll('.tree .panel-title').map((t) => t.text())).toEqual(['Demon', 'Lightning Spells', 'Cold Spells'])
    expect(skill(w, 'Summon Goatman').exists()).toBe(true)
    expect(skill(w, 'Demonic Mastery').exists()).toBe(true)
    const arrows = w.findAll('.tree')[0].findAll('line.arrow')
    expect(arrows).toHaveLength(1)
    const a = arrows[0].attributes()
    expect([a.x1, a.y1, a.x2, a.y2].map(Number)).toEqual([32, 24, 76, 24])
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

  it('shows the choice of the weapon set and sends it', async () => {
    const w = panel()
    expect(w.get('.swap .selector-label').text()).toBe('Weapon set')
    const buttons = w.findAll('.swap button')
    expect(buttons.map((b) => [b.text(), b.attributes('title'), b.classes().includes('on')])).toEqual([
      ['I', 'Weapon set I', true],
      ['II', 'Weapon set II', false],
    ])
    await buttons[1].trigger('click')
    expect(w.emitted('update:weaponSet')).toEqual([[1]])
  })

  it('puts the choice of the weapon set above the trees, in a block as wide as them', () => {
    const block = panel().get('.trees-block')
    expect([...block.element.children].map((c) => c.classList[0])).toEqual(['swap', 'trees'])
  })

  it('shows the composition of the level on hover, for the weapon set shown', async () => {
    const w = panel(SKILLS, 1)
    const level = skill(w, 'Fire Ball').get('.level')
    expect(w.findComponent({ name: 'StatSources' }).exists()).toBe(false)
    await level.trigger('mouseenter')
    expect(level.getComponent({ name: 'StatSources' }).props()).toMatchObject({
      lines: FIRE_BALL.sources[1],
      total: 21,
    })
    expect(level.text()).toContain('Harlequin Crest')
    await level.trigger('mouseleave')
    expect(w.findComponent({ name: 'StatSources' }).exists()).toBe(false)
  })

  it('keeps the tooltip as text: no item name to click', async () => {
    const shako: SourceLine = { ...item('Harlequin Crest', 2), itemId: 'shako' }
    const ball = { ...FIRE_BALL, sources: [[base(20), shako], []] as [SourceLine[], SourceLine[]] }
    const fire = { name: 'Fire Spells', skills: [FIRE_BOLT, WARMTH, ball, METEOR] }
    const w = panel({ ...SKILLS, trees: [fire, ...SKILLS.trees.slice(1)] })
    const level = skill(w, 'Fire Ball').get('.level')
    await level.trigger('mouseenter')
    expect(level.text()).toContain('Harlequin Crest')
    expect(level.find('button').exists()).toBe(false)
  })

  it('anchors the composition to the inner edge of the tree in the outer columns, so that it is not cut', () => {
    const at = (column: number) => cell({ id: 70 + column, name: `Column ${column}`, column, levels: [1, 1] })
    const w = panel({ ...SKILLS, trees: [{ name: 'Edges', skills: [at(1), at(2), at(3)] }, ...SKILLS.trees.slice(1)] })
    const anchors = [1, 2, 3].map((c) => skill(w, `Column ${c}`).get('.level').classes())
    expect(anchors.map((c) => [c.includes('anchor-left'), c.includes('anchor-right')])).toEqual([
      [true, false],
      [false, false],
      [false, true],
    ])
  })

  it('also shows the composition on keyboard focus, one at a time', async () => {
    const w = panel()
    const bolt = skill(w, 'Fire Bolt').get('.level')
    expect(bolt.attributes('tabindex')).toBe('0')
    await bolt.trigger('focus')
    expect(bolt.findComponent({ name: 'StatSources' }).props('total')).toBe(20)
    await skill(w, 'Fire Ball').get('.level').trigger('focus')
    expect(w.findAllComponents({ name: 'StatSources' })).toHaveLength(1)
    await skill(w, 'Fire Ball').get('.level').trigger('blur')
    expect(w.findComponent({ name: 'StatSources' }).exists()).toBe(false)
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
    expect([...block.element.children].map((c) => c.classList[0])).toEqual(['swap', 'trees', 'item-skills'])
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

  it('shows the composition of the level on hover and on keyboard focus', async () => {
    const w = panel(WITH_ITEMS)
    await list(w).get('.level').trigger('mouseenter')
    expect(list(w).getComponent({ name: 'StatSources' }).props()).toMatchObject({
      lines: TELEPORT.sources[0],
      total: 1,
    })
    await list(w).get('.level').trigger('mouseleave')
    expect(w.findComponent({ name: 'StatSources' }).exists()).toBe(false)
    await list(w).get('.level').trigger('focus')
    expect(list(w).findComponent({ name: 'StatSources' }).exists()).toBe(true)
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

    it('shows its composition on hover, apart from the one of the skill of the same id', async () => {
      const w = panel(BOTH)
      await cells(w)[1].get('.level').trigger('mouseenter')
      expect(list(w).findAllComponents({ name: 'StatSources' })).toHaveLength(1)
      expect(cells(w)[1].getComponent({ name: 'StatSources' }).props('lines')).toEqual(AURA.sources[0])
    })

    it('writes the mention in the language of the interface', () => {
      store.status = { language: 'fr', itemLanguage: 'en' } as Status
      expect(cells(panel(BOTH))[1].get('.aura').text()).toBe('Aura')
    })
  })

  it('follows the language of the items, except the choice of the weapon set', async () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    const tal: SourceLine = { kind: 'setBonus', name: 'Tal Rasha’s Wrappings', pieces: 3, itemId: null, value: 1 }
    const ball = { ...FIRE_BALL, sources: [[base(20), tal], []] as [SourceLine[], SourceLine[]] }
    const fire = { name: 'Fire Spells', skills: [FIRE_BOLT, WARMTH, ball, METEOR] }
    const w = panel({
      ...SKILLS,
      trees: [fire, ...SKILLS.trees.slice(1)],
      itemSkills: [{ ...TELEPORT, sources: [[tal], []] }],
    })
    expect(list(w).get('.panel-title').text()).toBe('Skills from items')
    expect(w.get('.swap .selector-label').text()).toBe("Jeu d'armes")
    expect(w.get('.swap button').attributes('title')).toBe("Jeu d'armes I")
    await list(w).get('.level').trigger('mouseenter')
    expect(list(w).text()).toContain('Tal Rasha’s Wrappings (3 pieces)')
    await skill(w, 'Fire Ball').get('.level').trigger('mouseenter')
    expect(skill(w, 'Fire Ball').text()).toContain('Tal Rasha’s Wrappings (3 pieces)')
  })
})
