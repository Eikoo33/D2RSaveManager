import BASE_INDEX from './assets/bases/index.json'
import CHARM_INDEX from './assets/charms/index.json'
import JEWELRY_INDEX from './assets/jewelry/index.json'
import UNIQUE_INDEX from './assets/uniques/index.json'

/** URL de chaque image d'un dossier d'assets, par nom de fichier sans extension (intégrées au build). */
function byName(files: Record<string, string>): Record<string, string> {
  return Object.fromEntries(Object.entries(files).map(([path, url]) => [path.split('/').pop()!.replace(/\.\w+$/, ''), url]))
}

/** Icônes des runes, gemmes et matériaux, nommées par code d'objet (assets/items). */
const ITEM_ICONS = byName(
  import.meta.glob<string>('./assets/items/*.{png,webp,gif,jpg}', { eager: true, import: 'default' }),
)

/** Images des objets de base et des objets divers (assets/bases), partagées entre plusieurs codes (index.json). */
const BASE_IMAGES = byName(import.meta.glob<string>('./assets/bases/*.png', { eager: true, import: 'default' }))
const BASE_ICONS: Record<string, string> = BASE_INDEX

/**
 * Objets dont l'image varie d'un exemplaire à l'autre : charmes (assets/charms), anneaux, amulettes et joyaux
 * (assets/jewelry). Leurs index.json donnent l'image propre de certains uniques.
 */
const VARIANT_IMAGES = byName(
  import.meta.glob<string>('./assets/{charms,jewelry}/*.png', { eager: true, import: 'default' }),
)
const UNIQUE_IMAGES: Record<string, string> = { ...CHARM_INDEX.uniques, ...JEWELRY_INDEX.uniques }
/**
 * Images de chaque code, dans l'ordre de la variante lue dans la sauvegarde (0, 1, 2…). Charmes : ordre vérifié sur une
 * capture du jeu pour les petits et les charmes géants ; cs2 : Crafted Sunder Charm, de base « Grand Charm ».
 * Anneaux, amulettes, joyaux : ordre vérifié sur des captures du jeu. Joyaux : 0 rose, 1 bleu, 2 orange, 3 vert, 4 rouge,
 * 5 blanc. Amulettes : 0 croix, 1 soleil, 2 pentacle. Anneaux (noms de diablo2.io décalés) : 0 chaîne et pierre
 * violette, 1 pierre bleue ronde, 2 pierre bleue carrée, 3 pierre orange, 4 pierre orange et griffe.
 */
const SMALL = ['smallcharm01', 'smallcharm02', 'smallcharm03']
const LARGE = ['mediumcharm01', 'mediumcharm02', 'mediumcharm03']
const GRAND = ['largecharm03', 'largecharm02', 'largecharm01']
const RINGS = ['ring3', 'ring4', 'ring5', 'ring1', 'ring2']
const AMULETS = ['amu1', 'amu2', 'amu3']
const JEWELS = ['jewel01', 'jewel02', 'jewel03', 'jewel04', 'jewel05', 'jewel06']
const VARIANTS: Record<string, string[]> = { cm1: SMALL, cm2: LARGE, cm3: GRAND, cs2: GRAND, rin: RINGS, amu: AMULETS, jew: JEWELS }

/** ce qui choisit l'image d'un objet, au-delà de son code : variante d'image, unique */
export interface ImageHints {
  graphic?: number | null
  uniqueId?: number | null
  setItemId?: number | null
}

/** Images propres des uniques et des pièces de set qui, dans le jeu, n'ont pas l'image de leur base (assets/uniques). */
const OWN_IMAGES = byName(import.meta.glob<string>('./assets/uniques/*.png', { eager: true, import: 'default' }))
const OWN_UNIQUES: Record<string, string> = UNIQUE_INDEX.uniques
const OWN_SETS: Record<string, string> = UNIQUE_INDEX.sets

function ownImage(hints?: ImageHints): string | undefined {
  const name =
    hints?.uniqueId != null ? OWN_UNIQUES[String(hints.uniqueId)] : hints?.setItemId != null ? OWN_SETS[String(hints.setItemId)] : undefined
  return name ? OWN_IMAGES[name] : undefined
}

/** image d'un charme, anneau, amulette ou joyau : celle de l'unique, sinon la variante lue dans la sauvegarde */
function variantImage(code: string, hints?: ImageHints): string | undefined {
  const variants = VARIANTS[code]
  if (!variants) return undefined
  const unique = hints?.uniqueId != null ? UNIQUE_IMAGES[String(hints.uniqueId)] : undefined
  if (unique && VARIANT_IMAGES[unique]) return VARIANT_IMAGES[unique]
  return VARIANT_IMAGES[variants[(hints?.graphic ?? 0) % variants.length]]
}

/** icône d'une rune, gemme ou d'un matériau (affichée aussi dans les châsses d'un objet) */
export const itemIcon = (code: string): string | undefined => ITEM_ICONS[code]

/** image réelle d'un objet : rune, gemme, matériau, charme, anneau, amulette, joyau, image propre d'un unique ou d'un set, ou objet de base (arme, armure, potion…) */
export const itemImage = (code: string, hints?: ImageHints): string | undefined => {
  const base = BASE_ICONS[code]
  return ITEM_ICONS[code] ?? variantImage(code, hints) ?? ownImage(hints) ?? (base ? BASE_IMAGES[base] : undefined)
}
