import type { ReferenceItem } from './api'

// Shared test data of the reference items, written like the answer of `GET /api/reference`: items described from the
// game tables, in English. Not part of the application.

/** unique with only its names: no picture of its own code, no base line, no property */
export const referenceItem = (over: Partial<ReferenceItem> = {}): ReferenceItem => ({
  key: 'unique:7',
  name: 'Bloodletter',
  baseName: 'Gladius',
  code: 'zzz',
  category: 'weap',
  categoryLabel: 'Weapons',
  quality: 'unique',
  qualityLabel: 'Unique',
  tier: null,
  uniqueId: 7,
  setItemId: null,
  setKey: null,
  invWidth: 1,
  invHeight: 3,
  requiredClass: null,
  levelReq: null,
  strengthReq: null,
  dexterityReq: null,
  defense: null,
  oneHandDamage: null,
  twoHandDamage: null,
  throwDamage: null,
  maxDurability: null,
  sockets: null,
  ethereal: false,
  properties: [],
  setBonuses: [],
  undescribed: 0,
  ...over,
})

/** unique armour: values in a range, fixed values and a value per level */
export const UNIQUE_ARMOUR = referenceItem({
  key: 'unique:251',
  name: "Arkaine's Valor",
  baseName: 'Balrog Skin',
  code: 'upl',
  category: 'tors',
  categoryLabel: 'Body armor',
  tier: 'elite',
  uniqueId: 251,
  invWidth: 2,
  levelReq: 85,
  strengthReq: 165,
  defense: { min: 410, max: 517 },
  maxDurability: 30,
  properties: [
    { text: '+(1-2) to All Skills', min: 1, max: 2 },
    { text: '+30% Faster Hit Recovery' },
    { text: '+(150-180)% Enhanced Defense', min: 150, max: 180 },
    { text: '+0.5 to Vitality per level' },
    { text: 'Physical Damage Received Reduced by (10-15)', min: 10, max: 15 },
  ],
})

/** set weapon: its own bonuses, then the partial bonuses of its set and the bonus of the full set */
export const SET_WEAPON = referenceItem({
  key: 'set:75',
  name: "Immortal King's Stone Crusher",
  baseName: 'Ogre Maul',
  code: '7m7',
  quality: 'set',
  qualityLabel: 'Set',
  tier: 'elite',
  uniqueId: null,
  setItemId: 75,
  setKey: 'Immortal King',
  invWidth: 2,
  invHeight: 4,
  levelReq: 76,
  strengthReq: 225,
  twoHandDamage: { min: 77, max: 106 },
  sockets: { min: 2, max: 2 },
  properties: [
    { text: '+40% Increased Attack Speed' },
    { text: '(35-40)% Chance of Crushing Blow', min: 35, max: 40 },
    { text: 'Indestructible' },
  ],
  setBonuses: [
    { own: true, pieces: 2, full: false, lines: ['Adds 211-397 Fire Damage'] },
    { own: true, pieces: 3, full: false, lines: ['Adds 7-477 Lightning Damage'] },
    { own: false, pieces: 2, full: false, lines: ['+50 to Attack Rating'] },
    { own: false, pieces: 3, full: false, lines: ['+75 to Attack Rating'] },
    { own: false, full: true, lines: ['+3 to Barbarian Skill Levels', '+150 to Life', 'All Resistances +50'] },
  ],
})

/** unique with a property that could not be described */
export const PARTLY_DESCRIBED = referenceItem({
  key: 'unique:351',
  name: 'Boneshade',
  baseName: 'Lich Wand',
  code: '7bw',
  tier: 'elite',
  uniqueId: 351,
  invHeight: 2,
  requiredClass: { id: 2, name: 'Necromancer' },
  levelReq: 79,
  strengthReq: 25,
  oneHandDamage: { min: 10, max: 31 },
  maxDurability: 17,
  properties: [{ text: '+2 to Necromancer Skill Levels' }, { text: '+25% Faster Cast Rate' }],
  undescribed: 1,
})

/** weapon held in one hand or in two, with the damage of both; nothing wears it out */
export const TWO_DAMAGES = referenceItem({
  key: 'unique:261',
  name: 'The Grandfather',
  baseName: 'Colossus Blade',
  code: '7gd',
  tier: 'elite',
  uniqueId: 261,
  invWidth: 2,
  invHeight: 4,
  levelReq: 81,
  strengthReq: 189,
  dexterityReq: 110,
  oneHandDamage: { min: 25, max: 65 },
  twoHandDamage: { min: 58, max: 115 },
  properties: [{ text: '+(150-250)% Enhanced Damage', min: 150, max: 250 }, { text: 'Indestructible' }],
})
