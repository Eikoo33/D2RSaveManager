import type { BadgeStat, DescribedItem, ItemStatBadge } from './api'
import { t } from './i18n'
import { CLASS_COLOR, CLASS_IMAGE } from './classIcons'

/**
 * Icônes d'état affichées dans les listes d'objets à la place des statistiques.
 *
 * Le backend choisit les statistiques d'un objet qui ont une icône et leur ordre (`DescribedItem.badges`) ; ce module
 * leur donne leur dessin (STAT_BADGES). Suivent l'état éthéré et les châsses, décidés ici.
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
}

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

/** dessin d'une icône de statistique : teinte, tracés, remplissages */
interface Look {
  color: string
  paths: string[]
  fills?: string[]
}

/** une statistique envoyée par le backend devient un badge ; `title` : sa ligne dans les propriétés */
type Draw = (badge: ItemStatBadge, title: string) => ItemBadge

/** badge d'une statistique : clé, dessin et format du nombre */
const icon =
  (key: string, look: Look, text: (badge: ItemStatBadge) => string): Draw =>
  (badge, title) => ({ key, paths: look.paths, fills: look.fills, color: look.color, text: text(badge), title })

/** formats du nombre : « +N » ou « N% » */
const plus = (b: ItemStatBadge) => `+${b.value}`
const percent = (b: ItemStatBadge) => `${b.value}%`

/**
 * Arbre de compétences d'un grand charme (« +1 to Fire Skills (Sorceress Only) ») : la classe entre parenthèses est
 * remplacée par son icône, placée devant le texte ; sans image connue, la ligne entière reste.
 */
const skillTab: Draw = (badge, title) => {
  const image = CLASS_IMAGE[badge.classId!]
  return {
    key: 'skilltab',
    paths: [],
    image,
    color: CLASS_COLOR[badge.classId!],
    text: image ? badge.text : title,
    title,
  }
}

/** le dessin de chaque statistique (une par valeur de BadgeStat : vue-tsc refuse un oubli) */
const STAT_BADGES: Record<BadgeStat, Draw> = {
  fireResist: icon('res-fire', ELEMENTS.fire, percent),
  coldResist: icon('res-cold', ELEMENTS.cold, percent),
  lightningResist: icon('res-lightning', ELEMENTS.lightning, percent),
  poisonResist: icon('res-poison', ELEMENTS.poison, percent),
  allResist: icon('res-all', ALL_RESIST, percent),
  minDamage: icon(
    'mindmg',
    // épée et flèche vers le bas (minimum)
    { color: '#c8d2dc', paths: [...SWORD, 'M3 1.5 V6.5 M1.2 4.7 L3 6.5 L4.8 4.7'] },
    plus,
  ),
  maxDamage: icon(
    'maxdmg',
    // épée et flèche vers le haut (maximum)
    { color: '#e6dcc8', paths: [...SWORD, 'M3 6.5 V1.5 M1.2 3.3 L3 1.5 L4.8 3.3'] },
    plus,
  ),
  enhancedDamage: icon(
    'ed',
    {
      color: '#ff8a5a',
      // deux épées croisées
      paths: [...SWORD, 'M2.5 2.5 L9 9 M2.5 2.5 H5 M2.5 2.5 V5', 'M11.5 7.5 L7.5 11.5', 'M9.5 9.5 L13.5 13.5'],
    },
    percent,
  ),
  attackSpeed: icon(
    'ias',
    // épée et traits de vitesse
    { color: '#ffd080', paths: [...SWORD, 'M1 2.5 H5 M1 5 H3.5 M1 7.5 H2.5'] },
    percent,
  ),
  castRate: icon(
    'fcr',
    // baguette et étincelles
    { color: '#c58cff', paths: ['M2.5 13.5 L10 6', 'M12 1.5 V5.5 M10 3.5 H14', 'M13.5 8 h0.01 M8 2 h0.01'] },
    percent,
  ),
  life: icon('life', flask('#ff5a5a'), plus),
  mana: icon('mana', flask('#5a8cff'), plus),
  manaPerKill: icon(
    'manakill',
    {
      color: '#5a8cff',
      // crâne (la victime)
      paths: [
        'M3.5 8 a4.5 4.5 0 1 1 9 0 V10.5 H10.5 V13 H5.5 V10.5 H3.5 Z',
        'M6.2 7.5 h0.01 M9.8 7.5 h0.01',
        'M7 13 V11 M9 13 V11',
      ],
    },
    plus,
  ),
  lifeLeech: icon('lifeleech', leech('#ff5a5a'), percent),
  manaLeech: icon('manaleech', leech('#5a8cff'), percent),
  runSpeed: icon(
    'frw',
    {
      color: '#c8e6a0',
      // botte et traits de vitesse
      paths: ['M7.5 2.5 V9 L12 10.5 c1.2 0.4 1.8 1.2 1.8 2.5 V13.5 H7.5 Z', 'M1.5 6 H5 M1 9 H5 M2 12 H5.5'],
    },
    percent,
  ),
  poisonDamage: icon(
    'poison',
    {
      color: '#7ed957',
      // lame d'où tombe une goutte de poison
      paths: [
        ...SWORD,
        'M12 9.2 c0 0 -1.9 2.3 -1.9 3.5 a1.9 1.9 0 0 0 3.8 0 c0 -1.2 -1.9 -3.5 -1.9 -3.5 Z',
      ],
      fills: ['', '', '', '#7ed957'],
    },
    // dégâts totaux sur la durée ; une plage (min-max) est affichée telle quelle
    (b) => (b.max === undefined ? plus(b) : `${b.value}-${b.max}`),
  ),
  hitRecovery: icon(
    'fhr',
    {
      color: '#ffb070',
      // flèche circulaire (récupération) autour d'un éclair (le coup reçu)
      paths: ['M13 8 a5 5 0 1 1 -1.5 -3.6', 'M11.8 1.6 V4.6 H14.8', 'M8.6 4.8 L6.8 8.2 H9.2 L7.4 11.4'],
    },
    percent,
  ),
  goldFind: icon(
    'gold',
    {
      color: '#e8c050',
      // pile de pièces
      paths: [
        'M3 5 a5 2 0 1 0 10 0 a5 2 0 1 0 -10 0 Z',
        'M3 5 V8 a5 2 0 0 0 10 0 V5',
        'M3 8 V11 a5 2 0 0 0 10 0 V8',
      ],
      fills: ['#e8c050'],
    },
    percent,
  ),
  magicFind: icon(
    'mf',
    {
      color: '#8c8cff',
      // étoile scintillante (objets magiques) et petite étincelle
      paths: [
        'M7 1.5 L8.4 5.6 L12.5 7 L8.4 8.4 L7 12.5 L5.6 8.4 L1.5 7 L5.6 5.6 Z',
        'M12.5 10.5 V14.5 M10.5 12.5 H14.5',
      ],
      fills: ['#8c8cff'],
    },
    percent,
  ),
  skillTab,
}

/** statistiques choisies par le backend, dans son ordre */
const stats: Rule = (item) =>
  (item.badges ?? []).map((badge) => STAT_BADGES[badge.stat](badge, item.properties[badge.property]))

const RULES: Rule[] = [stats, ethereal, sockets]

export function itemBadges(item: DescribedItem): ItemBadge[] {
  return RULES.flatMap((rule) => rule(item) ?? [])
}
