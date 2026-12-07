import type { DescribedItem } from './api'
import { t } from './i18n'
import { CLASS_COLOR, CLASS_IMAGE, classIndexFromName } from './classIcons'

/**
 * Icônes d'état affichées dans les listes d'objets à la place des statistiques.
 *
 * Pour ajouter une icône : écrire une règle (objet -> badge ou null) et l'ajouter à RULES.
 * L'ordre de RULES est l'ordre d'affichage.
 */
export interface ItemBadge {
  /** identifiant stable (clé de rendu, classe CSS `badge-<key>`) */
  key: string
  /** tracés SVG (viewBox 0 0 16 16, trait), dessinés dans l'ordre ; vide = texte seul */
  paths: string[]
  /** image affichée à la place des tracés (icône de classe, par exemple) */
  image?: string
  /** teinte du badge (#rrggbb) : texte, tracés et bordure ; pour une image, sa bordure seule */
  color?: string
  /** couleurs de remplissage des tracés, dans l'ordre (tracé sans couleur : trait seul) */
  fills?: string[]
  /** texte court affiché à côté de l'icône (un nombre, par exemple) */
  text?: string
  /** infobulle, et texte lu par les lecteurs d'écran */
  title: string
}

/** une règle donne zéro, un ou plusieurs badges */
type Rule = (item: DescribedItem) => ItemBadge | ItemBadge[] | null

/** objet éthéré */
const ethereal: Rule = (item) =>
  item.ethereal
    ? {
        key: 'ethereal',
        // silhouette de spectre
        paths: ['M4 14 V7 a4 4 0 0 1 8 0 V14 l-2 -1.5 -2 1.5 -2 -1.5 Z', 'M6.5 7.5 h0.01 M9.5 7.5 h0.01'],
        title: t('badge.ethereal'),
      }
    : null

/** sockets : seulement s'il y en a, avec leur nombre */
const sockets: Rule = (item) =>
  item.sockets > 0
    ? {
        key: 'sockets',
        // trou de châsse
        paths: ['M8 2.5 a5.5 5.5 0 1 1 0 11 a5.5 5.5 0 1 1 0 -11 Z', 'M8 5.5 a2.5 2.5 0 1 1 0 5 a2.5 2.5 0 1 1 0 -5 Z'],
        text: String(item.sockets),
        title: t('badge.sockets', {
          total: t(item.sockets === 1 ? 'badge.socketCountOne' : 'badge.socketCount', { n: item.sockets }),
          used: t(item.socketed.length === 1 ? 'badge.socketsFilledOne' : 'badge.socketsFilled', {
            n: item.socketed.length,
          }),
        }),
      }
    : null

/** propriété « +N aux compétences d'un arbre (Classe uniquement) », en anglais ou en français ; groupe 1 : la classe */
const SKILL_TAB = /^\+\d+ .*\((.+) (?:Only|uniquement)\)$/i

/**
 * Grand charme : son « +1 to … Skills », la propriété qui fait sa valeur.
 * La classe entre parenthèses est remplacée par son icône, placée devant le texte.
 */
const grandCharmSkill: Rule = (item) => {
  if (item.code !== 'cm3') return null
  for (const prop of item.properties) {
    const m = SKILL_TAB.exec(prop)
    if (!m) continue
    const cls = classIndexFromName(m[1])
    return {
      key: 'skilltab',
      paths: [],
      image: cls >= 0 ? CLASS_IMAGE[cls] : undefined,
      color: cls >= 0 ? CLASS_COLOR[cls] : undefined,
      // sans icône connue, on garde la classe dans le texte
      text: cls >= 0 && CLASS_IMAGE[cls] ? prop.replace(/\s*\([^)]*\)\s*$/, '') : prop,
      title: prop,
    }
  }
  return null
}

/** résistances élémentaires : icône et teinte par élément */
const ELEMENTS = {
  fire: {
    color: '#ff7a45',
    // flamme
    paths: ['M8 14.5 c-3 0 -4.5 -2 -4.5 -4.5 c0 -2.5 2 -3.5 2.5 -6 c1 1 1.5 2 1.5 3 c0.8 -0.6 1.3 -1.8 1.2 -3.5 c2 1.5 3.8 4 3.8 6.5 c0 2.5 -1.5 4.5 -4.5 4.5 Z'],
  },
  cold: {
    color: '#7cc7ff',
    // flocon
    paths: ['M8 1.5 V14.5 M2.4 4.75 L13.6 11.25 M2.4 11.25 L13.6 4.75', 'M6.5 2.5 L8 4 L9.5 2.5 M6.5 13.5 L8 12 L9.5 13.5'],
  },
  lightning: {
    color: '#ffd84a',
    // éclair
    paths: ['M9.5 1.5 L4 9 H7.5 L6.5 14.5 L12 7 H8.5 Z'],
  },
  poison: {
    color: '#7fdc5c',
    // goutte et bulle
    paths: ['M8 2 C8 2 3.5 7 3.5 10 a4.5 4.5 0 0 0 9 0 C12.5 7 8 2 8 2 Z', 'M6.3 10.5 a1.2 1.2 0 1 0 0.01 0'],
  },
} as const
type Element = keyof typeof ELEMENTS

/** propriétés de résistance, en anglais et en français ; groupe « n » : la valeur */
const RESIST_PATTERNS: [Element | 'all', RegExp][] = [
  ['fire', /^(?:Fire Resist \+(?<n>\d+)%|Résistance au Feu\s*:\s*\+(?<n2>\d+)%)$/i],
  ['cold', /^(?:Cold Resist \+(?<n>\d+)%|Résistance au Froid\s*:\s*\+(?<n2>\d+)%)$/i],
  ['lightning', /^(?:Lightning Resist \+(?<n>\d+)%|Résistance à la Foudre\s*:\s*\+(?<n2>\d+)%)$/i],
  ['poison', /^(?:Poison Resist \+(?<n>\d+)%|Résistance au Poison\s*:\s*\+(?<n2>\d+)%)$/i],
  ['all', /^(?:All Resistances \+(?<n>\d+)|\+(?<n2>\d+) à toutes les résistances)$/i],
]

/** toutes résistances : disque en quatre quarts aux couleurs des éléments, cerclé */
const ALL_RESIST = {
  color: '#e8d8b0',
  paths: [
    'M8 8 L8 2 A6 6 0 0 1 14 8 Z',
    'M8 8 L14 8 A6 6 0 0 1 8 14 Z',
    'M8 8 L8 14 A6 6 0 0 1 2 8 Z',
    'M8 8 L2 8 A6 6 0 0 1 8 2 Z',
    'M8 2 a6 6 0 1 1 0 12 a6 6 0 1 1 0 -12 Z',
  ],
  fills: [ELEMENTS.fire.color, ELEMENTS.cold.color, ELEMENTS.lightning.color, ELEMENTS.poison.color],
}

/**
 * objets dont les statistiques s'affichent en icônes : charmes (petit cm1, grand cm2, géant cm3), joyaux (jew, colossal
 * cjw), anneaux (rin) et amulettes (amu)
 */
const STAT_CODES = new Set(['cm1', 'cm2', 'cm3', 'jew', 'cjw', 'rin', 'amu'])

/** charme, joyau, anneau ou amulette : une icône par résistance (feu, froid, foudre, poison, toutes), avec son pourcentage */
const charmResists: Rule = (item) => {
  if (!STAT_CODES.has(item.code)) return null
  const badges: ItemBadge[] = []
  for (const prop of item.properties) {
    for (const [kind, re] of RESIST_PATTERNS) {
      const m = re.exec(prop)
      if (!m) continue
      const n = m.groups?.n ?? m.groups?.n2
      const look = kind === 'all' ? ALL_RESIST : { ...ELEMENTS[kind], fills: undefined }
      badges.push({ key: `res-${kind}`, paths: [...look.paths], fills: look.fills, color: look.color, text: `${n}%`, title: prop })
      break
    }
  }
  return badges
}

/** flasque (contour + liquide rempli de sa couleur), pour la vie et le mana */
const flask = (color: string) => ({
  color,
  paths: ['M3.5 10 a4.5 4.5 0 0 0 9 0 Z', 'M6.5 2 H9.5 M7 2 V5.5 a4.5 4.5 0 1 0 2 0 V2'],
  fills: [color],
})

/** vol de vie ou de mana : goutte de sa couleur et crocs */
const leech = (color: string) => ({
  color,
  paths: ['M8 1.5 C8 1.5 3.5 6.5 3.5 9.5 a4.5 4.5 0 0 0 9 0 C12.5 6.5 8 1.5 8 1.5 Z', 'M5.8 9 L6.8 11.5 L7.8 9 M8.2 9 L9.2 11.5 L10.2 9'],
})

/** épée (lame, garde, poignée), base des icônes de dégâts et de vitesse d'attaque */
const SWORD = ['M13.5 2.5 L7 9 M13.5 2.5 H11 M13.5 2.5 V5', 'M4.5 7.5 L8.5 11.5', 'M6.5 9.5 L2.5 13.5']

/** statistiques des charmes : icône, teinte, motifs en / fr (groupe « n » : la valeur) et format du nombre */
const CHARM_STATS: { key: string; color: string; paths: string[]; fills?: string[]; re: RegExp; text: (n: string) => string }[] = [
  {
    key: 'mindmg',
    color: '#c8d2dc',
    // épée et flèche vers le bas (minimum)
    paths: [...SWORD, 'M3 1.5 V6.5 M1.2 4.7 L3 6.5 L4.8 4.7'],
    re: /^(?:\+(?<n>\d+) to Minimum Damage|\+(?<n2>\d+) aux dégâts min\.?)$/i,
    text: (n) => `+${n}`,
  },
  {
    key: 'maxdmg',
    color: '#e6dcc8',
    // épée et flèche vers le haut (maximum)
    paths: [...SWORD, 'M3 6.5 V1.5 M1.2 3.3 L3 1.5 L4.8 3.3'],
    re: /^(?:\+(?<n>\d+) to Maximum Damage|\+(?<n2>\d+) aux dégâts max\.?)$/i,
    text: (n) => `+${n}`,
  },
  {
    key: 'ed',
    color: '#ff8a5a',
    // deux épées croisées
    paths: [
      ...SWORD,
      'M2.5 2.5 L9 9 M2.5 2.5 H5 M2.5 2.5 V5',
      'M11.5 7.5 L7.5 11.5',
      'M9.5 9.5 L13.5 13.5',
    ],
    re: /^(?:\+(?<n>\d+)% Enhanced Damage|\+(?<n2>\d+)% de dégâts supplémentaires)$/i,
    text: (n) => `${n}%`,
  },
  {
    key: 'ias',
    color: '#ffd080',
    // épée et traits de vitesse
    paths: [...SWORD, 'M1 2.5 H5 M1 5 H3.5 M1 7.5 H2.5'],
    re: /^(?:\+(?<n>\d+)% Increased Attack Speed|\+(?<n2>\d+)% à la vitesse d['’]attaque)$/i,
    text: (n) => `${n}%`,
  },
  {
    key: 'fcr',
    color: '#c58cff',
    // baguette et étincelles
    paths: ['M2.5 13.5 L10 6', 'M12 1.5 V5.5 M10 3.5 H14', 'M13.5 8 h0.01 M8 2 h0.01'],
    re: /^(?:\+(?<n>\d+)% Faster Cast Rate|Vitesse de sort très rapide\s*:\s*\+(?<n2>\d+)%)$/i,
    text: (n) => `${n}%`,
  },
  {
    key: 'life',
    ...flask('#ff5a5a'),
    re: /^(?:\+(?<n>\d+) to Life|\+(?<n2>\d+) aux points de vie)$/i,
    text: (n) => `+${n}`,
  },
  {
    key: 'mana',
    ...flask('#5a8cff'),
    re: /^(?:\+(?<n>\d+) to Mana|\+(?<n2>\d+) au Mana)$/i,
    text: (n) => `+${n}`,
  },
  {
    key: 'manakill',
    color: '#5a8cff',
    // crâne (la victime)
    paths: ['M3.5 8 a4.5 4.5 0 1 1 9 0 V10.5 H10.5 V13 H5.5 V10.5 H3.5 Z', 'M6.2 7.5 h0.01 M9.8 7.5 h0.01', 'M7 13 V11 M9 13 V11'],
    re: /^(?:\+(?<n>\d+) to Mana after each Kill|\+(?<n2>\d+) de mana après chaque victime)$/i,
    text: (n) => `+${n}`,
  },
  { key: 'lifeleech', ...leech('#ff5a5a'), re: /^(?:(?<n>\d+)% Life stolen per hit|(?<n2>\d+)% de vie volée à chaque coup)$/i, text: (n) => `${n}%` },
  { key: 'manaleech', ...leech('#5a8cff'), re: /^(?:(?<n>\d+)% Mana stolen per hit|(?<n2>\d+)% de mana volé à chaque coup)$/i, text: (n) => `${n}%` },
  {
    key: 'frw',
    color: '#c8e6a0',
    // botte et traits de vitesse
    paths: ['M7.5 2.5 V9 L12 10.5 c1.2 0.4 1.8 1.2 1.8 2.5 V13.5 H7.5 Z', 'M1.5 6 H5 M1 9 H5 M2 12 H5.5'],
    re: /^(?:\+(?<n>\d+)% Faster Run\/Walk|\+(?<n2>\d+)% à la Marche\/Course)$/i,
    text: (n) => `${n}%`,
  },
  {
    key: 'poison',
    color: '#7ed957',
    // lame d'où tombe une goutte de poison
    paths: [
      'M13.5 2.5 L7 9 M13.5 2.5 H11 M13.5 2.5 V5',
      'M4.5 7.5 L8.5 11.5',
      'M6.5 9.5 L2.5 13.5',
      'M12 9.2 c0 0 -1.9 2.3 -1.9 3.5 a1.9 1.9 0 0 0 3.8 0 c0 -1.2 -1.9 -3.5 -1.9 -3.5 Z',
    ],
    fills: ['', '', '', '#7ed957'],
    // dégâts totaux sur la durée ; une plage (min-max) est affichée telle quelle
    re: /^(?:\+(?<n>\d+) poison damage over \d+ seconds|Adds (?<a>\d+)-(?<b>\d+) poison damage over \d+ seconds|\+(?<n2>\d+) pts de dégâts de Poison en \d+ s|Ajoute (?<c>\d+) à (?<d>\d+) pts de dégâts de Poison en \d+ s)$/i,
    text: (n) => (n.includes('-') ? n : `+${n}`),
  },
  {
    key: 'fhr',
    color: '#ffb070',
    // flèche circulaire (récupération) autour d'un éclair (le coup reçu)
    paths: ['M13 8 a5 5 0 1 1 -1.5 -3.6', 'M11.8 1.6 V4.6 H14.8', 'M8.6 4.8 L6.8 8.2 H9.2 L7.4 11.4'],
    re: /^(?:\+(?<n>\d+)% Faster Hit Recovery|Récupération très rapide après un coup\s*:\s*\+(?<n2>\d+)%)$/i,
    text: (n) => `${n}%`,
  },
  {
    key: 'gold',
    color: '#e8c050',
    // pile de pièces
    paths: [
      'M3 5 a5 2 0 1 0 10 0 a5 2 0 1 0 -10 0 Z',
      'M3 5 V8 a5 2 0 0 0 10 0 V5',
      'M3 8 V11 a5 2 0 0 0 10 0 V8',
    ],
    fills: ['#e8c050'],
    re: /^(?:(?<n>\d+)% Extra Gold from Monsters|(?<n2>\d+)% d['’]or suppl\. sur les monstres)$/i,
    text: (n) => `${n}%`,
  },
  {
    key: 'mf',
    color: '#8c8cff',
    // étoile scintillante (objets magiques) et petite étincelle
    paths: [
      'M7 1.5 L8.4 5.6 L12.5 7 L8.4 8.4 L7 12.5 L5.6 8.4 L1.5 7 L5.6 5.6 Z',
      'M12.5 10.5 V14.5 M10.5 12.5 H14.5',
    ],
    fills: ['#8c8cff'],
    re: /^(?:(?<n>\d+)% Better Chance of Getting Magic Items|(?<n2>\d+)% de chances suppl\. d['’]obtenir des objets magiques)$/i,
    text: (n) => `${n}%`,
  },
]

/**
 * charme, joyau, anneau ou amulette : dégâts min et max, dégâts améliorés, vitesse d'attaque, vitesse de sort, vie, mana,
 * mana par victime, vol de vie et de mana, vitesse de course, poison, récupération après un coup, or, objets magiques, chacun avec son icône et sa valeur */
const charmStats: Rule = (item) => {
  if (!STAT_CODES.has(item.code)) return null
  const badges: ItemBadge[] = []
  for (const stat of CHARM_STATS) {
    for (const prop of item.properties) {
      const m = stat.re.exec(prop)
      if (!m) continue
      // chaque motif a des groupes nommés, et chacune de ses alternatives capture n, n2, a-b ou c-d
      const g = m.groups!
      const n = g.n ?? g.n2 ?? (g.a ? `${g.a}-${g.b}` : `${g.c}-${g.d}`)
      badges.push({ key: stat.key, paths: stat.paths, fills: stat.fills, color: stat.color, text: stat.text(n), title: prop })
      break
    }
  }
  return badges
}

const RULES: Rule[] = [grandCharmSkill, charmStats, charmResists, ethereal, sockets]

export function itemBadges(item: DescribedItem): ItemBadge[] {
  return RULES.flatMap((rule) => rule(item) ?? [])
}
