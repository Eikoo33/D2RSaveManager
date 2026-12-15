import { mount, type VueWrapper } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import type { ItemRecord, SkillBonus, SkillCell, SkillTrees, Status } from '../api'
import { provideSourceTones } from '../charmTones'
import { store } from '../store'
import SkillsSummary from './SkillsSummary.vue'

type W = VueWrapper<InstanceType<typeof SkillsSummary>>

/** compétence d'un arbre avec ses points investis */
const cell = (id: number, base: number): SkillCell => ({
  id,
  name: `Skill ${id}`,
  icon: '',
  row: 1,
  column: 1,
  requiredLevel: 1,
  requires: [],
  base,
  levels: [base, base],
  sources: [[], []],
  element: null,
})

/** bonus de compétence ; `over` remplace les champs donnés */
const bonus = (over: Partial<SkillBonus>): SkillBonus => ({
  kind: 'allSkills',
  value: 1,
  target: null,
  source: 'item',
  name: 'Harlequin Crest',
  pieces: null,
  itemId: null,
  ...over,
})

const SET_I: SkillBonus[] = [
  bonus({ kind: 'allSkills', value: 2, name: 'Harlequin Crest' }),
  bonus({ kind: 'classSkills', value: 1, name: 'Tal Rasha’s Adjudication', source: 'ownSetBonus' }),
  bonus({
    kind: 'tree',
    value: 2,
    target: 'Fire Spells',
    source: 'setBonus',
    name: 'Tal Rasha’s Wrappings',
    pieces: 3,
  }),
  bonus({ kind: 'skill', value: 3, target: 'Frozen Orb', name: 'Spectral Shard' }),
  bonus({ kind: 'otherSkill', value: 1, target: 'Teleport', name: 'Enigma' }),
]
const SKILLS: SkillTrees = {
  trees: [
    { name: 'Fire Spells', skills: [cell(36, 1), cell(47, 20)] },
    { name: 'Lightning Spells', skills: [cell(38, 0)] },
    { name: 'Cold Spells', skills: [cell(64, 20), cell(45, 1)] },
  ],
  itemSkills: [],
  bonuses: [SET_I, [bonus({ kind: 'allSkills', value: 1, name: 'Spirit' })]],
}

/** résumé d'une Sorcière (classe 1) */
const summary = (skills: SkillTrees = SKILLS, weaponSet = 0, classId = 1): W =>
  mount(SkillsSummary, { props: { skills, weaponSet, classId } })
/** lignes d'un tableau : chaque cellule */
const rows = (w: W, table: string) =>
  w.findAll(`table.${table} tr`).map((r) => r.findAll('th, td').map((c) => c.text()))

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('résumé des compétences', () => {
  it('invite à cliquer sur une compétence pour son détail', () => {
    expect(summary().get('.hint').text()).toBe('Click a skill to see the detail of its level.')
  })

  it('points investis : une ligne par arbre, puis le total', () => {
    const w = summary()
    expect(w.get('.points .panel-title').text()).toBe('Points invested')
    expect(rows(w, 'points')).toEqual([
      ['Fire Spells', '21'],
      ['Lightning Spells', '0'],
      ['Cold Spells', '21'],
      ['Total', '42'],
    ])
    expect(w.get('table.points tr:last-child').classes()).toContain('total')
  })

  it('bonus des objets du jeu d’armes affiché : le bonus selon sa sorte, puis sa source', () => {
    const w = summary()
    expect(w.get('.bonuses .panel-title').text()).toBe('Skill bonuses from items, weapon set I')
    expect(rows(w, 'bonuses')).toEqual([
      ['+2 to All Skills', 'Harlequin Crest'],
      ['+1 to Sorceress Skills', 'Tal Rasha’s Adjudication (set bonus)'],
      ['+2 to Fire Spells', 'Tal Rasha’s Wrappings (3 pieces)'],
      ['+3 to Frozen Orb', 'Spectral Shard'],
      ['+1 to Teleport', 'Enigma'],
    ])
    // bonus propre d'un objet de set en vert de set, bonus d'un set complet en or du jeu
    const set = w.findAll('table.bonuses tr').map((r) => [r.classes('q-set'), r.classes('q-set-bonus')])
    expect(set).toEqual([
      [false, false],
      [true, false],
      [false, true],
      [false, false],
      [false, false],
    ])
    expect(rows(summary(SKILLS, 1), 'bonuses')).toEqual([['+1 to All Skills', 'Spirit']])
    expect(summary(SKILLS, 1).get('.bonuses .panel-title').text()).toBe('Skill bonuses from items, weapon set II')
  })

  it('source d’un bonus : nom d’objet en bouton qui demande à montrer l’objet ; set complet en texte', async () => {
    const bonuses: SkillBonus[] = [
      bonus({ name: 'Harlequin Crest', itemId: 'shako' }),
      bonus({ source: 'ownSetBonus', name: 'Tal Rasha’s Adjudication', itemId: 'amu' }),
      bonus({ source: 'setBonus', name: 'Tal Rasha’s Wrappings', pieces: 3 }),
    ]
    const w = summary({ ...SKILLS, bonuses: [bonuses, []] })
    expect(rows(w, 'bonuses').map((r) => r[1])).toEqual([
      'Harlequin Crest',
      'Tal Rasha’s Adjudication (set bonus)',
      'Tal Rasha’s Wrappings (3 pieces)',
    ])
    const links = w.findAll('table.bonuses td button.link')
    expect(links.map((b) => [b.text(), b.attributes('type')])).toEqual([
      ['Harlequin Crest', 'button'],
      ['Tal Rasha’s Adjudication (set bonus)', 'button'],
    ])
    await links[1].trigger('click')
    await links[0].trigger('click')
    expect(w.emitted('pick')).toEqual([['amu'], ['shako']])
  })

  it("la ligne entière d'un bonus venu d'un charme prend sa couleur ; les autres sources gardent la leur", () => {
    const bonuses: SkillBonus[] = [
      bonus({ name: 'Grand Charm', itemId: 'c' }),
      bonus({ name: 'Hellfire Torch', itemId: 't' }),
      bonus({ name: 'Annihilus', itemId: 'a' }),
      bonus({ name: 'Harlequin Crest', itemId: 's' }),
      bonus({ source: 'setBonus', name: 'Tal Rasha’s Wrappings', pieces: 3 }),
    ]
    const record = (id: string, category: string, uniqueId: number | null = null) =>
      ({ id, item: { category, uniqueId } }) as unknown as ItemRecord
    const Sheet = defineComponent(() => {
      provideSourceTones(
        ref([record('c', 'char'), record('t', 'char', 400), record('a', 'char', 381), record('s', 'helm')]),
      )
      return () => h(SkillsSummary, { skills: { ...SKILLS, bonuses: [bonuses, []] }, weaponSet: 0, classId: 1 })
    })
    const tones = mount(Sheet)
      .findAll('table.bonuses tr')
      .map((r) => r.classes().filter((c) => c.startsWith('tone-')))
    expect(tones).toEqual([['tone-charm'], ['tone-torch'], ['tone-annihilus'], [], []])
  })

  it('sans nom de classe connu, des compétences de classe sans la nommer', () => {
    const w = summary({ ...SKILLS, bonuses: [[bonus({ kind: 'classSkills', value: 1 })], []] }, 0, 99)
    expect(rows(w, 'bonuses')).toEqual([['+1 to class skills', 'Harlequin Crest']])
  })

  it("compétences d'un élément : le texte du jeu après la valeur, source en lien ; en français aussi", async () => {
    const fire = (target: string) =>
      summary({
        ...SKILLS,
        bonuses: [[bonus({ kind: 'elementSkills', value: 1, target, name: 'Magefist', itemId: 'gloves' })], []],
      })
    const w = fire('to Fire Skills')
    expect(rows(w, 'bonuses')).toEqual([['+1 to Fire Skills', 'Magefist']])
    await w.get('table.bonuses td button.link').trigger('click')
    expect(w.emitted('pick')).toEqual([['gloves']])
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    expect(rows(fire('aux compétences de Feu'), 'bonuses')).toEqual([['+1 aux compétences de Feu', 'Magefist']])
  })

  it("aura d'un objet : son niveau et son nom comme dans le jeu, dans la langue des objets", () => {
    const aura = (target: string) =>
      summary({
        ...SKILLS,
        bonuses: [[bonus({ kind: 'aura', value: 1, target, name: 'Faith', itemId: 'bow' })], []],
      })
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(rows(aura('Fanaticism'), 'bonuses')).toEqual([['Level 1 Fanaticism Aura When Equipped', 'Faith']])
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(rows(aura('Fanatisme'), 'bonuses')).toEqual([['Aura Fanatisme de niveau 1 quand équipé', 'Faith']])
  })

  it('sans bonus des objets, le dit en une ligne', () => {
    const w = summary({ ...SKILLS, bonuses: [[], SET_I] })
    expect(w.find('table.bonuses').exists()).toBe(false)
    expect(w.get('.bonuses .none').text()).toBe('No skill bonus from items.')
  })

  it('titres, total et ligne sans bonus dans la langue de l’interface ; bonus et sources dans celle des objets', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    const w = summary()
    expect(w.get('.hint').text()).toBe('Cliquez sur une compétence pour voir le détail de son niveau.')
    expect(w.get('.points .panel-title').text()).toBe('Points investis')
    expect(w.get('.bonuses .panel-title').text()).toBe("Bonus de compétences des objets, jeu d'armes I")
    expect(rows(w, 'bonuses')[1]).toEqual(['+1 to Sorceress Skills', 'Tal Rasha’s Adjudication (set bonus)'])
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    const v = summary()
    expect(v.get('.points .panel-title').text()).toBe('Points invested')
    expect(rows(v, 'points').at(-1)).toEqual(['Total', '42'])
    expect(v.get('.bonuses .panel-title').text()).toBe('Skill bonuses from items, weapon set I')
    expect(rows(v, 'bonuses')[2]).toEqual(['+2 à Fire Spells', 'Tal Rasha’s Wrappings (3 pièces)'])
    expect(summary({ ...SKILLS, bonuses: [[], []] }).get('.bonuses .none').text()).toBe('No skill bonus from items.')
  })

  it('en français', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = summary()
    expect(w.get('.points .panel-title').text()).toBe('Points investis')
    expect(rows(w, 'points').at(-1)).toEqual(['Total', '42'])
    expect(w.get('.bonuses .panel-title').text()).toBe("Bonus de compétences des objets, jeu d'armes I")
    expect(rows(w, 'bonuses').map((r) => r[0])).toEqual([
      '+2 à toutes les compétences',
      '+1 aux compétences de la classe Sorcière',
      '+2 à Fire Spells',
      '+3 à Frozen Orb',
      '+1 à Teleport',
    ])
    expect(rows(w, 'bonuses')[2][1]).toBe('Tal Rasha’s Wrappings (3 pièces)')
    const none = summary({ ...SKILLS, bonuses: [[bonus({ kind: 'classSkills' })], []] }, 0, 99)
    expect(rows(none, 'bonuses')[0][0]).toBe('+1 aux compétences de classe')
    expect(summary({ ...SKILLS, bonuses: [[], []] }).get('.bonuses .none').text()).toBe(
      'Aucun bonus de compétences des objets.',
    )
  })
})
