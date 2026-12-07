import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, Status } from './api'
import { itemBadges } from './itemBadges'
import { store } from './store'

function item(over: Partial<DescribedItem> = {}): DescribedItem {
  return { code: 'cm1', ethereal: false, sockets: 0, socketed: [], properties: [], ...over } as DescribedItem
}

/** ce que montre chaque badge : clé, texte, infobulle */
const shown = (it: DescribedItem) => itemBadges(it).map((b) => [b.key, b.text, b.title])

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('objet éthéré et châsses', () => {
  it("n'affiche rien pour un objet ordinaire", () => {
    expect(itemBadges(item({ code: 'hax', properties: ['+20% Enhanced Damage'] }))).toEqual([])
  })

  it("montre l'état éthéré et le nombre de châsses, dans la langue de l'interface", () => {
    const sock = item({ code: 'hax', ethereal: true, sockets: 3, socketed: [item(), item()] })
    expect(shown(sock)).toEqual([
      ['ethereal', undefined, 'Ethereal'],
      ['sockets', '3', '3 sockets (2 filled)'],
    ])
    store.status = { language: 'fr' } as Status
    expect(shown(sock)).toEqual([
      ['ethereal', undefined, 'Éthéré'],
      ['sockets', '3', '3 châsses (2 remplies)'],
    ])
  })

  it('accorde « remplie » au singulier quand une seule châsse est remplie', () => {
    store.status = { language: 'fr' } as Status
    expect(shown(item({ code: 'hax', sockets: 4, socketed: [item()] }))).toEqual([['sockets', '4', '4 châsses (1 remplie)']])
  })

  it("met « châsse » au singulier quand l'objet n'en a qu'une", () => {
    const one = item({ code: 'rin', sockets: 1, socketed: [item()] })
    expect(shown(one)).toEqual([['sockets', '1', '1 socket (1 filled)']])
    store.status = { language: 'fr' } as Status
    expect(shown(one)).toEqual([['sockets', '1', '1 châsse (1 remplie)']])
  })
})

describe('compétences des charmes géants', () => {
  it('remplace la classe par son icône et sa couleur', () => {
    const [badge] = itemBadges(item({ code: 'cm3', properties: ['+15 to Life', '+1 to Fire Skills (Sorceress Only)'] }))
      .filter((b) => b.key === 'skilltab')
    expect(badge.text).toBe('+1 to Fire Skills')
    expect(badge.title).toBe('+1 to Fire Skills (Sorceress Only)')
    expect(badge.color).toBe('#6fa8ff')
    expect(badge.image?.endsWith('/sorceress.webp')).toBe(true)
    expect(badge.paths).toEqual([])
  })

  it('reconnaît la propriété en français', () => {
    const [badge] = itemBadges(item({ code: 'cm3', properties: ['+1 aux compétences de Malédictions (Nécromancien uniquement)'] }))
    expect([badge.key, badge.text, badge.color]).toEqual(['skilltab', '+1 aux compétences de Malédictions', '#9bd17a'])
  })

  it("garde la classe dans le texte quand elle n'est pas reconnue", () => {
    const [badge] = itemBadges(item({ code: 'cm3', properties: ['+1 to Odd Skills (Pirate Only)'] }))
    expect(badge).toMatchObject({ key: 'skilltab', text: '+1 to Odd Skills (Pirate Only)', image: undefined, color: undefined })
  })

  it("ne s'applique qu'aux charmes géants qui ont une telle propriété", () => {
    expect(itemBadges(item({ code: 'cm2', properties: ['+1 to Fire Skills (Sorceress Only)'] }))).toEqual([])
    expect(itemBadges(item({ code: 'cm3', properties: ['Level 5 Fire Skills'] }))).toEqual([])
  })
})

describe('résistances', () => {
  it('donne une icône par élément, avec son pourcentage, en anglais et en français', () => {
    const ring = item({
      code: 'rin',
      properties: [
        'Fire Resist +11%',
        'Résistance au Froid : +12%',
        'Lightning Resist +13%',
        'Résistance au Poison : +14%',
        'Résistance à la Foudre : +5%',
      ],
    })
    expect(shown(ring)).toEqual([
      ['res-fire', '11%', 'Fire Resist +11%'],
      ['res-cold', '12%', 'Résistance au Froid : +12%'],
      ['res-lightning', '13%', 'Lightning Resist +13%'],
      ['res-poison', '14%', 'Résistance au Poison : +14%'],
      ['res-lightning', '5%', 'Résistance à la Foudre : +5%'],
    ])
    const fire = itemBadges(ring)[0]
    expect([fire.color, fire.fills, fire.paths.length]).toEqual(['#ff7a45', undefined, 1])
  })

  it('montre toutes les résistances en un disque aux couleurs des quatre éléments', () => {
    const [en] = itemBadges(item({ code: 'amu', properties: ['All Resistances +20'] }))
    const [fr] = itemBadges(item({ code: 'jew', properties: ['+15 à toutes les résistances'] }))
    expect([en.key, en.text, fr.key, fr.text]).toEqual(['res-all', '20%', 'res-all', '15%'])
    expect(en.fills).toEqual(['#ff7a45', '#7cc7ff', '#ffd84a', '#7fdc5c'])
    expect(en.paths).toHaveLength(5)
  })
})

describe('statistiques des charmes, joyaux, anneaux et amulettes', () => {
  it("affiche chaque statistique reconnue dans l'ordre fixe des icônes, avec son format", () => {
    const charm = item({
      code: 'cm2',
      properties: [
        '+40% Better Chance of Getting Magic Items',
        '+3 to Minimum Damage',
        '+10 aux dégâts max.',
        '+30% Enhanced Damage',
        "+15% à la vitesse d'attaque",
        '+10% Faster Cast Rate',
        '+20 to Life',
        '+17 au Mana',
        '+1 to Mana after each Kill',
        '3% Life stolen per hit',
        '2% de mana volé à chaque coup',
        '+5% Faster Run/Walk',
        'Récupération très rapide après un coup : +8%',
        '10% Extra Gold from Monsters',
        'Une propriété sans icône',
      ],
    })
    expect(shown(charm).map(([key, text]) => [key, text])).toEqual([
      ['mindmg', '+3'],
      ['maxdmg', '+10'],
      ['ed', '30%'],
      ['ias', '15%'],
      ['fcr', '10%'],
      ['life', '+20'],
      ['mana', '+17'],
      ['manakill', '+1'],
      ['lifeleech', '3%'],
      ['manaleech', '2%'],
      ['frw', '5%'],
      ['fhr', '8%'],
      ['gold', '10%'],
    ])
  })

  it('reconnaît la chance de trouver des objets magiques', () => {
    expect(shown(item({ code: 'cjw', properties: ['7% Better Chance of Getting Magic Items'] }))).toEqual([
      ['mf', '7%', '7% Better Chance of Getting Magic Items'],
    ])
    expect(itemBadges(item({ properties: ["7% de chances suppl. d'obtenir des objets magiques"] }))[0].fills).toEqual([
      '#8c8cff',
    ])
  })

  it('montre la vie dans une flasque remplie de sa couleur', () => {
    const [life] = itemBadges(item({ properties: ['+20 aux points de vie'] }))
    expect([life.key, life.color, life.fills]).toEqual(['life', '#ff5a5a', ['#ff5a5a']])
  })

  it('ne garde que la première propriété qui correspond à une statistique', () => {
    expect(shown(item({ properties: ['+20 to Life', '+5 to Life'] }))).toEqual([['life', '+20', '+20 to Life']])
  })

  it('affiche les dégâts de poison totaux, ou leur plage', () => {
    const text = (prop: string) => itemBadges(item({ properties: [prop] }))[0].text
    expect(text('+51 poison damage over 3 seconds')).toBe('+51')
    expect(text('Adds 10-20 poison damage over 2 seconds')).toBe('10-20')
    expect(text('+30 pts de dégâts de Poison en 4 s')).toBe('+30')
    expect(text('Ajoute 5 à 9 pts de dégâts de Poison en 2 s')).toBe('5-9')
  })

  it("ne s'applique pas aux autres objets", () => {
    expect(itemBadges(item({ code: 'cap', properties: ['+20 to Life', 'Fire Resist +11%'] }))).toEqual([])
  })
})

describe('ordre des icônes', () => {
  it("place la compétence, puis les statistiques, les résistances, l'état éthéré et les châsses", () => {
    const charm = item({
      code: 'cm3',
      ethereal: true,
      sockets: 1,
      properties: ['Fire Resist +5%', '+20 to Life', '+1 to Fire Skills (Sorceress Only)'],
    })
    expect(itemBadges(charm).map((b) => b.key)).toEqual(['skilltab', 'life', 'res-fire', 'ethereal', 'sockets'])
  })
})
