import type { DollSlot } from './components/EquipmentDoll.vue'

/**
 * Poupées d'équipement, partagées par la disposition d'un personnage (CharacterLayout) et l'aperçu de « Déplacer
 * vers… » (ItemMoveDialog).
 */

// poupée du personnage sur une grille de 8 × 7 cases (la main droite est à gauche de l'écran, comme dans le jeu)
export const DOLL_COLS = 8
export const DOLL_ROWS = 7
export const SLOTS: DollSlot[] = [
  { key: 'rhand', locations: [4, 11], x: 0, y: 1, w: 2, h: 4 },
  { key: 'head', locations: [1], x: 3, y: 0, w: 2, h: 2 },
  { key: 'neck', locations: [2], x: 5, y: 1, w: 1, h: 1 },
  { key: 'torso', locations: [3], x: 3, y: 2, w: 2, h: 3 },
  { key: 'lhand', locations: [5, 12], x: 6, y: 1, w: 2, h: 4 },
  { key: 'gloves', locations: [10], x: 0, y: 5, w: 2, h: 2 },
  { key: 'rring', locations: [6], x: 2, y: 5, w: 1, h: 1 },
  { key: 'belt', locations: [8], x: 3, y: 5, w: 2, h: 1 },
  { key: 'lring', locations: [7], x: 5, y: 5, w: 1, h: 1 },
  { key: 'boots', locations: [9], x: 6, y: 5, w: 2, h: 2 },
]

// mercenaire : arme, tête, torse et main gauche (bouclier), sur une grille de 6 × 5 cases
export const MERC_COLS = 6
export const MERC_ROWS = 5
export const MERC_SLOTS: DollSlot[] = [
  { key: 'rhand', locations: [4], x: 0, y: 0, w: 2, h: 4 },
  { key: 'head', locations: [1], x: 2, y: 0, w: 2, h: 2 },
  { key: 'torso', locations: [3], x: 2, y: 2, w: 2, h: 3 },
  { key: 'lhand', locations: [5], x: 4, y: 0, w: 2, h: 4 },
]
