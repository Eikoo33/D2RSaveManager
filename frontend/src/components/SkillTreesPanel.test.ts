import { mount, type VueWrapper } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemSkillLine, SkillCell, SkillTrees, SourceLine, Status } from '../api'
import { store } from '../store'
import fireBall from '../assets/skills/fireball.png'
import SkillTreesPanel from './SkillTreesPanel.vue'

type W = VueWrapper<InstanceType<typeof SkillTreesPanel>>

const base = (value: number): SourceLine => ({ kind: 'base', name: null, pieces: null, itemId: null, value })
const item = (name: string, value: number): SourceLine => ({ kind: 'item', name, pieces: null, itemId: null, value })

/** compétence d'un arbre ; `over` remplace les champs donnés */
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
/** cellule de la compétence nommée (nom écrit, ou texte de remplacement de son icône) */
const skill = (w: W, name: string) =>
  w.findAll('.skill').find((c) => c.text().includes(name) || c.find(`img[alt="${name}"]`).exists())!

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('arbres de compétences', () => {
  it('montre les trois arbres côte à côte, chacun titré de son nom', () => {
    const w = panel()
    expect(w.findAll('.tree .panel-title').map((t) => t.text())).toEqual([
      'Fire Spells',
      'Lightning Spells',
      'Cold Spells',
    ])
  })

  it('place chaque compétence à sa ligne et à sa colonne', () => {
    const w = panel()
    expect(skill(w, 'Fire Ball').attributes('style')).toContain('grid-area: 3 / 2')
    expect(skill(w, 'Warmth').attributes('style')).toContain('grid-area: 2 / 3')
  })

  it('montre l’icône de la compétence, son nom en infobulle ; son nom écrit sans image', () => {
    const w = panel()
    const icon = skill(w, 'Fire Ball').get('img.skill-icon')
    expect(icon.attributes()).toMatchObject({ src: fireBall, alt: 'Fire Ball', title: 'Fire Ball' })
    expect(skill(w, 'Fire Bolt').find('img').exists()).toBe(false)
    expect(skill(w, 'Fire Bolt').get('.skill-icon.no-image').text()).toBe('Fire Bolt')
  })

  it('donne à la grille 6 lignes de 84 px, assez pour que la flèche vers la ligne suivante se voie', () => {
    const grid = panel().get('.tree .grid')
    expect(grid.attributes('style')).toContain('height: 504px')
    expect(grid.attributes('style')).toContain('--row: 84px')
    expect(grid.get('svg.arrows').attributes('height')).toBe('504')
  })

  it('trace une flèche du centre de l’icône de chaque prérequis jusqu’au bord de celle de la compétence', () => {
    const w = panel()
    const arrows = w.findAll('.tree')[0].findAll('line.arrow').map((l) => {
      const a = l.attributes()
      return [a.x1, a.y1, a.x2, a.y2].map(Number)
    })
    // colonnes de 64 px (centre à 32 + 64 × (colonne - 1)), lignes de 84 px, icône de 40 px à 4 px du haut : le
    // centre d'une icône est à 24 + 84 × (ligne - 1) ; la pointe s'arrête là où le trait entre dans l'icône
    expect(arrows[0]).toEqual([96, 24, 96, 172])
    expect(arrows[1].slice(0, 3)).toEqual([96, 192, 160 - (64 * 20) / 168])
    expect(arrows[1][3]).toBe(340)
    expect(arrows[2]).toEqual([160, 108, 160, 340])
    expect(w.findAll('.tree')[1].findAll('line.arrow')).toHaveLength(0)
  })

  it('grise la flèche (trait et pointe) vers une compétence sans point, même montée par les objets', async () => {
    // Meteor : aucun point investi, niveau 1 par les objets avec les deux jeux d'armes ; Fire Ball : 20 points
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

  it('trace une flèche horizontale vers une compétence de la même ligne', () => {
    const goatman = cell({ id: 60, name: 'Summon Goatman', row: 1, column: 1 })
    const mastery = cell({ id: 61, name: 'Demonic Mastery', row: 1, column: 2, requires: [60] })
    const w = panel({ ...SKILLS, trees: [{ name: 'Demon', skills: [goatman, mastery] }, ...SKILLS.trees.slice(1)] })
    const a = w.get('.tree line.arrow').attributes()
    expect([a.x1, a.y1, a.x2, a.y2].map(Number)).toEqual([32, 24, 76, 24])
  })

  it('omet sans message la flèche d’un prérequis absent de l’arbre ; le reste s’affiche', () => {
    // Demonic Mastery requiert Summon Goatman (dans l'arbre) et une compétence 99 qui n'y est pas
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

  it('n’écrit aucun niveau pour une compétence sans point ni bonus, estompée comme dans le jeu', () => {
    const w = panel()
    expect(skill(w, 'Warmth').find('.level').exists()).toBe(false)
    expect(skill(w, 'Warmth').classes()).toContain('unlearned')
    expect(skill(w, 'Fire Bolt').classes()).not.toContain('unlearned')
  })

  it('écrit le niveau dans la couleur du texte quand les objets ne le montent pas, en bleu sinon', () => {
    const w = panel()
    const bolt = skill(w, 'Fire Bolt').get('.level')
    expect(bolt.text()).toBe('20')
    expect(bolt.classes()).not.toContain('raised')
    const ball = skill(w, 'Fire Ball').get('.level')
    expect(ball.text()).toBe('23')
    expect(ball.classes()).toContain('raised')
  })

  it('marque une compétence au niveau venu des seuls objets : carré en pointillés, icône à demi estompée', async () => {
    // Meteor : aucun point investi, niveau 1 par les objets avec le jeu d'armes I, 0 avec le II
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

  it('suit le jeu d’armes affiché', () => {
    const w = panel(SKILLS, 1)
    expect(skill(w, 'Fire Ball').get('.level').text()).toBe('21')
  })

  it('montre le choix du jeu d’armes et le transmet', async () => {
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

  it('pose le choix du jeu d’armes au-dessus des arbres, dans un bloc à leur largeur', () => {
    const block = panel().get('.trees-block')
    expect([...block.element.children].map((c) => c.classList[0])).toEqual(['swap', 'trees'])
  })

  it('montre la composition du niveau au survol, pour le jeu d’armes affiché', async () => {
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

  it('l’infobulle reste du texte : aucun nom d’objet cliquable', async () => {
    const shako: SourceLine = { ...item('Harlequin Crest', 2), itemId: 'shako' }
    const ball = { ...FIRE_BALL, sources: [[base(20), shako], []] as [SourceLine[], SourceLine[]] }
    const fire = { name: 'Fire Spells', skills: [FIRE_BOLT, WARMTH, ball, METEOR] }
    const w = panel({ ...SKILLS, trees: [fire, ...SKILLS.trees.slice(1)] })
    const level = skill(w, 'Fire Ball').get('.level')
    await level.trigger('mouseenter')
    expect(level.text()).toContain('Harlequin Crest')
    expect(level.find('button').exists()).toBe(false)
  })

  it('ancre la composition au bord intérieur de l’arbre dans les colonnes du bord : elle n’est pas coupée', () => {
    const at = (column: number) => cell({ id: 70 + column, name: `Column ${column}`, column, levels: [1, 1] })
    const w = panel({ ...SKILLS, trees: [{ name: 'Edges', skills: [at(1), at(2), at(3)] }, ...SKILLS.trees.slice(1)] })
    const anchors = [1, 2, 3].map((c) => skill(w, `Column ${c}`).get('.level').classes())
    expect(anchors.map((c) => [c.includes('anchor-left'), c.includes('anchor-right')])).toEqual([
      [true, false],
      [false, false],
      [false, true],
    ])
  })

  it('montre aussi la composition au focus du clavier, une seule à la fois', async () => {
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

describe('choix d’une compétence, détaillée dans la colonne de droite', () => {
  it('l’icône est un bouton : un clic émet la compétence choisie, même sans niveau', async () => {
    const w = panel()
    const button = skill(w, 'Fire Ball').get('button.pick')
    expect(button.attributes('type')).toBe('button')
    await button.trigger('click')
    await skill(w, 'Warmth').get('button.pick').trigger('click')
    expect(w.emitted('select')).toEqual([['tree-47'], ['tree-37']])
  })

  it('distingue la compétence choisie ; la choisir de nouveau émet null', async () => {
    const w = panel(SKILLS, 0, 'tree-47')
    const pressed = (name: string) => skill(w, name).get('button.pick').attributes('aria-pressed')
    expect(skill(w, 'Fire Ball').classes()).toContain('selected')
    expect(skill(w, 'Fire Bolt').classes()).not.toContain('selected')
    expect([pressed('Fire Ball'), pressed('Fire Bolt')]).toEqual(['true', 'false'])
    await skill(w, 'Fire Ball').get('button.pick').trigger('click')
    expect(w.emitted('select')).toEqual([[null]])
  })

  it('une compétence des objets se choisit de même par son icône', async () => {
    const w = panel({ ...SKILLS, itemSkills: [TELEPORT] }, 0, 'item-54')
    const teleport = w.get('.item-skill')
    expect(teleport.classes()).toContain('selected')
    expect(teleport.get('button.pick').attributes('aria-pressed')).toBe('true')
    await teleport.get('button.pick').trigger('click')
    expect(w.emitted('select')).toEqual([[null]])
  })
})

describe('compétences des objets', () => {
  const WITH_ITEMS = { ...SKILLS, itemSkills: [TELEPORT] }
  const list = (w: W) => w.get('.item-skills')

  it('aucun cadre sans compétence donnée par les objets hors de la classe', () => {
    expect(panel().find('.item-skills').exists()).toBe(false)
  })

  it('les montre dans un cadre sous les arbres, dans leur bloc, titré comme un arbre', () => {
    const w = panel(WITH_ITEMS)
    const block = w.get('.trees-block')
    expect([...block.element.children].map((c) => c.classList[0])).toEqual(['swap', 'trees', 'item-skills'])
    expect(list(w).classes()).toContain('panel')
    expect(list(w).get('.panel-title').text()).toBe('Skills from items')
  })

  it('montre chacune comme dans un arbre : icône, niveau bleu dans le carré en pointillés, puis son nom', () => {
    const teleport = list(panel(WITH_ITEMS)).get('.skill.item-skill')
    expect([...teleport.element.children].map((c) => c.classList[0])).toEqual(['pick', 'level', 'name'])
    expect(teleport.classes()).toContain('from-items')
    expect(teleport.get('.level').text()).toBe('1')
    expect(teleport.get('.level').classes()).toContain('raised')
    expect(teleport.get('.name').text()).toBe('Teleport')
  })

  it('montre son icône, avec son nom en infobulle', () => {
    const w = panel({ ...SKILLS, itemSkills: [{ ...TELEPORT, icon: 'fireball', name: 'Fire Ball' }] })
    expect(list(w).get('img.skill-icon').attributes()).toMatchObject({ src: fireBall, alt: 'Fire Ball' })
    const unknown = { ...TELEPORT, icon: 'nosuchskill' }
    expect(panel({ ...SKILLS, itemSkills: [unknown] }).find('.item-skills img').exists()).toBe(false)
  })

  it('ne montre que celles qui ont un niveau pour le jeu d’armes affiché ; plus de cadre quand aucune n’en a', async () => {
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

  it('montre la composition du niveau au survol et au focus du clavier', async () => {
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

  it('en français', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    expect(list(panel(WITH_ITEMS)).get('.panel-title').text()).toBe('Compétences des objets')
  })

  describe("aura d'un objet", () => {
    const AURA: ItemSkillLine = { ...TELEPORT, aura: true, levels: [3, 0], sources: [[item('Faith', 3)], []] }
    const BOTH = { ...SKILLS, itemSkills: [TELEPORT, AURA] }
    const cells = (w: W) => list(w).findAll('.item-skill')

    it('montrée après la compétence de même id, avec son niveau et la mention « Aura » sous son nom', () => {
      const [skill, aura] = cells(panel(BOTH))
      expect(skill.find('.aura').exists()).toBe(false)
      expect(aura.classes()).toContain('item-aura')
      expect([...aura.element.children].map((c) => c.classList[0])).toEqual(['pick', 'level', 'name', 'aura'])
      expect(aura.get('.level').text()).toBe('3')
      expect(aura.get('.aura').text()).toBe('Aura')
    })

    it('se choisit à part de la compétence de même id', async () => {
      const w = panel(BOTH, 0, 'aura-54')
      expect(cells(w).map((c) => c.classes().includes('selected'))).toEqual([false, true])
      await cells(w)[0].get('button.pick').trigger('click')
      await cells(w)[1].get('button.pick').trigger('click')
      expect(w.emitted('select')).toEqual([['item-54'], [null]])
    })

    it('sa composition au survol, à part de celle de la compétence de même id', async () => {
      const w = panel(BOTH)
      await cells(w)[1].get('.level').trigger('mouseenter')
      expect(list(w).findAllComponents({ name: 'StatSources' })).toHaveLength(1)
      expect(cells(w)[1].getComponent({ name: 'StatSources' }).props('lines')).toEqual(AURA.sources[0])
    })

    it('la mention suit la langue de l’interface', () => {
      store.status = { language: 'fr', itemLanguage: 'en' } as Status
      expect(cells(panel(BOTH))[1].get('.aura').text()).toBe('Aura')
    })
  })

  it('ses textes suivent la langue des objets, le choix du jeu d’armes celle de l’interface', async () => {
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
