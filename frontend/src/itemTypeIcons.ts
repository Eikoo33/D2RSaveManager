import type { ItemRecord } from './api'
import { itemImage, type ImageHints } from './itemIcons'

/**
 * Icône du type d'objet pour les listes et les layouts : l'image réelle si le projet en a une (runes, gemmes,
 * matériaux dans assets/items ; armes, armures et objets divers dans assets/bases), sinon un pictogramme SVG
 * original par catégorie (anneaux, amulettes, charmes, joyaux…).
 *
 * Pour ajouter une catégorie : un tracé (viewBox 0 0 24 24, trait) dans CATEGORY_PATHS ;
 * pour un objet précis (par code) : dans CODE_PATHS.
 */
const CATEGORY_PATHS: Record<string, string[]> = {
  // casque
  helm: ['M5 15 a7 7 0 0 1 14 0 v3 h-14 Z', 'M12 8 v-3', 'M9.5 15 v3', 'M14.5 15 v3'],
  // armure
  tors: ['M8 4 l-4 3 v4 l2 1 v8 h12 v-8 l2 -1 v-4 l-4 -3 q-2 2 -4 2 q-2 0 -4 -2 Z', 'M12 6 v14'],
  // bouclier
  shld: ['M12 3 l7 3 v5 c0 5 -3 8 -7 10 c-4 -2 -7 -5 -7 -10 v-5 Z', 'M12 6 v12', 'M7.5 11 h9'],
  // gants
  glov: [
    'M8 21 v-6 l-3 -3 1.2 -1.2 2 1.6 v-7.4 a1.2 1.2 0 0 1 2.4 0 v5 v-6.5 a1.2 1.2 0 0 1 2.4 0 v6.5 v-5.5 a1.2 1.2 0 0 1 2.4 0 v5.5 v-3.5 a1.2 1.2 0 0 1 2.4 0 v8 l-1.5 6 Z',
  ],
  // bottes
  boot: ['M7 3 h5.5 v10 l5.5 2.5 a2 2 0 0 1 1 1.8 v2.7 h-12 Z', 'M7 7 h5.5'],
  // ceinture
  belt: ['M3 9.5 h18 v5 h-18 Z', 'M10 8.5 h4 v7 h-4 Z', 'M12 12 h3'],
  // arme : épée
  weap: ['M19 3 h2 v2 l-10 10 -2 -2 Z', 'M6 12 l6 6', 'M8 16 l-4 4', 'M4.5 18.5 l1 1'],
  // anneau
  ring: ['M12 9 a5.5 5.5 0 1 1 0 11 a5.5 5.5 0 1 1 0 -11 Z', 'M10 9.4 l2 -4.4 2 4.4'],
  // amulette
  amul: ['M6 3 q6 9 12 0', 'M12 12 l3.5 4 -3.5 5 -3.5 -5 Z'],
  // charme
  char: ['M8 3 h8 l1 3 v13 l-5 2 -5 -2 v-13 Z', 'M10 9 l2 2 2 -2', 'M10 14 h4'],
  // joyau
  jewl: ['M12 3 l7.5 4.5 v9 l-7.5 4.5 -7.5 -4.5 v-9 Z', 'M12 8 l3.5 2 v4 l-3.5 2 -3.5 -2 v-4 Z'],
  // rune (sans image)
  rune: ['M6 5 h12 l2 14 h-16 Z', 'M11 9 l2 3 -2 3'],
  // gemme (sans image)
  gem: ['M7 4 h10 l4 5 -9 11 -9 -11 Z', 'M3 9 h18', 'M9 4 l3 5 3 -5'],
  // potion
  poti: ['M10 3 h4 v5 l4 6 a5 5 0 0 1 -4.5 7 h-3 a5 5 0 0 1 -4.5 -7 l4 -6 Z', 'M7.5 14 h9'],
  // divers : parchemin
  misc: ['M6 5 h11 a2 2 0 0 1 0 4 h-1 v10 h-10 a2 2 0 0 1 0 -4 h1 Z', 'M9 10 h4', 'M9 13 h4'],
}

/**
 * Pictogrammes propres à un code d'objet, prioritaires sur la catégorie.
 * Charmes : la hauteur du pictogramme suit leur taille dans l'inventaire (1, 2 ou 3 cases).
 */
const CODE_PATHS: Record<string, string[]> = {
  // petit charme (1 case)
  cm1: ['M8.5 8.5 h7 v7 h-7 Z', 'M10.5 12 h3'],
  // grand charme (2 cases)
  cm2: ['M8.5 5 h7 v14 h-7 Z', 'M10.5 9.5 h3', 'M10.5 14.5 h3'],
  // charme géant (3 cases)
  cm3: ['M8.5 2 h7 v20 h-7 Z', 'M10.5 7 h3', 'M10.5 12 h3', 'M10.5 17 h3'],
}

export type ItemTypeIcon = { kind: 'image'; src: string } | { kind: 'svg'; paths: string[] }

/** `hints` : variante d'image et unique de l'objet (charmes), quand on a l'objet décrit */
export function itemTypeIcon(code: string, category: string, hints?: ImageHints): ItemTypeIcon {
  const src = itemImage(code, hints)
  if (src) return { kind: 'image', src }
  return { kind: 'svg', paths: CODE_PATHS[code] ?? CATEGORY_PATHS[category] ?? CATEGORY_PATHS.misc }
}

/** icône d'un objet lu (grille ou poupée) : celle de son type, avec sa variante d'image et son unique */
export const recordIcon = (r: ItemRecord): ItemTypeIcon => itemTypeIcon(r.item.code, r.item.category, r.item)
