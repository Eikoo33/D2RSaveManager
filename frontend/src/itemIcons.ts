import BASE_INDEX from './assets/bases/index.json'
import CHARM_INDEX from './assets/charms/index.json'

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

/** Images des charmes (assets/charms) : trois variantes par taille, et l'image propre des charmes uniques. */
const CHARM_IMAGES = byName(import.meta.glob<string>('./assets/charms/*.png', { eager: true, import: 'default' }))
const CHARM_UNIQUES: Record<string, string> = CHARM_INDEX.uniques
/**
 * Images de chaque taille, dans l'ordre de la variante lue dans la sauvegarde (0, 1, 2), vérifié sur une capture du jeu
 * pour les petits et les charmes géants. cs2 : Crafted Sunder Charm, de base « Grand Charm ».
 */
const SMALL = ['smallcharm01', 'smallcharm02', 'smallcharm03']
const LARGE = ['mediumcharm01', 'mediumcharm02', 'mediumcharm03']
const GRAND = ['largecharm03', 'largecharm02', 'largecharm01']
const CHARM_VARIANTS: Record<string, string[]> = { cm1: SMALL, cm2: LARGE, cm3: GRAND, cs2: GRAND }

/** ce qui choisit l'image d'un objet, au-delà de son code : variante d'image, unique */
export interface ImageHints {
  graphic?: number | null
  uniqueId?: number | null
}

/** image d'un charme : celle de l'unique, sinon la variante lue dans la sauvegarde */
function charmImage(code: string, hints?: ImageHints): string | undefined {
  const variants = CHARM_VARIANTS[code]
  if (!variants) return undefined
  const unique = hints?.uniqueId != null ? CHARM_UNIQUES[String(hints.uniqueId)] : undefined
  if (unique && CHARM_IMAGES[unique]) return CHARM_IMAGES[unique]
  return CHARM_IMAGES[variants[(hints?.graphic ?? 0) % variants.length]]
}

/** icône d'une rune, gemme ou d'un matériau (affichée aussi dans les châsses d'un objet) */
export const itemIcon = (code: string): string | undefined => ITEM_ICONS[code]

/** image réelle d'un objet : rune, gemme, matériau, charme, ou objet de base (arme, armure, potion…) */
export const itemImage = (code: string, hints?: ImageHints): string | undefined => {
  const base = BASE_ICONS[code]
  return ITEM_ICONS[code] ?? charmImage(code, hints) ?? (base ? BASE_IMAGES[base] : undefined)
}
