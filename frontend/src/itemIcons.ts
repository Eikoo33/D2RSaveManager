import BASE_INDEX from './assets/bases/index.json'
import CHARM_INDEX from './assets/charms/index.json'
import JEWELRY_INDEX from './assets/jewelry/index.json'
import UNIQUE_INDEX from './assets/uniques/index.json'

/** URL of each image of an assets folder, by file name without its extension (bundled in the build). */
function byName(files: Record<string, string>): Record<string, string> {
  return Object.fromEntries(Object.entries(files).map(([path, url]) => [path.split('/').pop()!.replace(/\.\w+$/, ''), url]))
}

/** Icons of the runes, gems and materials, named by item code (assets/items). */
const ITEM_ICONS = byName(
  import.meta.glob<string>('./assets/items/*.{png,webp,gif,jpg}', { eager: true, import: 'default' }),
)

/** Images of the base items and of the miscellaneous items (assets/bases), shared by several codes (index.json). */
const BASE_IMAGES = byName(import.meta.glob<string>('./assets/bases/*.png', { eager: true, import: 'default' }))
const BASE_ICONS: Record<string, string> = BASE_INDEX

/**
 * Items whose image varies from one copy to another: charms (assets/charms), rings, amulets and jewels
 * (assets/jewelry). Their index.json files give the own image of some uniques.
 */
const VARIANT_IMAGES = byName(
  import.meta.glob<string>('./assets/{charms,jewelry}/*.png', { eager: true, import: 'default' }),
)
const UNIQUE_IMAGES: Record<string, string> = { ...CHARM_INDEX.uniques, ...JEWELRY_INDEX.uniques }
/**
 * Images of each code, in the order of the variant read in the save (0, 1, 2…). Charms: order checked on a screenshot
 * of the game for the small charms and the grand charms; cs2: Crafted Sunder Charm, whose base is "Grand Charm". Rings,
 * amulets, jewels: order checked on screenshots of the game. Jewels: 0 pink, 1 blue, 2 orange, 3 green, 4 red, 5 white.
 * Amulets: 0 cross, 1 sun, 2 pentacle. Rings (the names of diablo2.io are shifted): 0 chain and purple stone, 1 round
 * blue stone, 2 square blue stone, 3 orange stone, 4 orange stone and claw.
 */
const SMALL = ['smallcharm01', 'smallcharm02', 'smallcharm03']
const LARGE = ['mediumcharm01', 'mediumcharm02', 'mediumcharm03']
const GRAND = ['largecharm03', 'largecharm02', 'largecharm01']
const RINGS = ['ring3', 'ring4', 'ring5', 'ring1', 'ring2']
const AMULETS = ['amu1', 'amu2', 'amu3']
const JEWELS = ['jewel01', 'jewel02', 'jewel03', 'jewel04', 'jewel05', 'jewel06']
const VARIANTS: Record<string, string[]> = { cm1: SMALL, cm2: LARGE, cm3: GRAND, cs2: GRAND, rin: RINGS, amu: AMULETS, jew: JEWELS }

/** what chooses the image of an item, beyond its code: image variant, unique */
export interface ImageHints {
  graphic?: number | null
  uniqueId?: number | null
  setItemId?: number | null
}

/** Own images of the uniques and set pieces that do not have the image of their base in the game (assets/uniques). */
const OWN_IMAGES = byName(import.meta.glob<string>('./assets/uniques/*.png', { eager: true, import: 'default' }))
const OWN_UNIQUES: Record<string, string> = UNIQUE_INDEX.uniques
const OWN_SETS: Record<string, string> = UNIQUE_INDEX.sets

function ownImage(hints?: ImageHints): string | undefined {
  const name =
    hints?.uniqueId != null ? OWN_UNIQUES[String(hints.uniqueId)] : hints?.setItemId != null ? OWN_SETS[String(hints.setItemId)] : undefined
  return name ? OWN_IMAGES[name] : undefined
}

/** image of a charm, ring, amulet or jewel: the one of the unique, otherwise the variant read in the save */
function variantImage(code: string, hints?: ImageHints): string | undefined {
  const variants = VARIANTS[code]
  if (!variants) return undefined
  const unique = hints?.uniqueId != null ? UNIQUE_IMAGES[String(hints.uniqueId)] : undefined
  if (unique && VARIANT_IMAGES[unique]) return VARIANT_IMAGES[unique]
  return VARIANT_IMAGES[variants[(hints?.graphic ?? 0) % variants.length]]
}

/** icon of a rune, gem or material (also shown in the sockets of an item) */
export const itemIcon = (code: string): string | undefined => ITEM_ICONS[code]

/**
 * real image of an item: rune, gem, material, charm, ring, amulet, jewel, own image of a unique or of a set, or base
 * item (weapon, armour, potion…)
 */
export const itemImage = (code: string, hints?: ImageHints): string | undefined => {
  const base = BASE_ICONS[code]
  return ITEM_ICONS[code] ?? variantImage(code, hints) ?? ownImage(hints) ?? (base ? BASE_IMAGES[base] : undefined)
}
