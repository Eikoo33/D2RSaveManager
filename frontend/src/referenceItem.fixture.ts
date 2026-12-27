import type { ReferenceItem } from './api'

// Shared test data of the reference items. The constants are answers of `GET /api/reference`, in English, copied from
// the backend (`backend/testdata/golden`, or the route itself): copy them again when the backend changes these answers.
// Not part of the application.

/** not an answer: a unique with only its names, that a test completes. Its code has no picture */
export const referenceItem = (over: Partial<ReferenceItem> = {}): ReferenceItem => ({
  key: 'unique:154',
  name: 'Bloodletter',
  baseName: 'Gladius',
  code: 'zzz',
  category: 'weap',
  categoryLabel: 'Weapons',
  quality: 'unique',
  qualityLabel: 'Unique',
  tier: null,
  uniqueId: 154,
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

/** refusals of the route: status, code and message, in the language of the interface (`error-reference-*.json`) */
export const REFUSALS: [number, string, string][] = [
  [404, 'NOT_FOUND', 'Unique or set item not found: unique:9999'],
  [404, 'NOT_FOUND', 'Objet unique ou de set introuvable : unique:9999'],
  [400, 'MISSING_PARAMETER', 'Missing parameter: key'],
  [400, 'MISSING_PARAMETER', 'Paramètre manquant : key'],
]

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
    { text: '+0.5 to Vitality Per Level' },
    { text: 'Damage Reduced by (10-15)', min: 10, max: 15 },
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
    { text: 'Indestructible' },
    { text: '+40% Increased Attack Speed' },
    { text: '+200% Enhanced Damage' },
    { text: '+200% Damage to Demons' },
    { text: '+200% Damage to Undead' },
    { text: '+(35-40)% Chance of Crushing Blow', min: 35, max: 40 },
  ],
  setBonuses: [
    { own: true, pieces: 2, full: false, lines: ['Adds 211-397 fire damage'] },
    { own: true, pieces: 3, full: false, lines: ['Adds 7-477 lightning damage'] },
    { own: true, pieces: 4, full: false, lines: ['Adds 127-364 cold damage'] },
    { own: true, pieces: 5, full: false, lines: ['+204 poison damage over 6 seconds'] },
    { own: true, pieces: 6, full: false, lines: ['Adds 250-361 magic damage'] },
    { own: false, pieces: 2, full: false, lines: ['+50 to Attack Rating'] },
    { own: false, pieces: 3, full: false, lines: ['+75 to Attack Rating'] },
    { own: false, pieces: 4, full: false, lines: ['+125 to Attack Rating'] },
    { own: false, pieces: 5, full: false, lines: ['+200 to Attack Rating'] },
    {
      own: false,
      full: true,
      lines: ['+3 to Barbarian Skill Levels', '+150 to Life', 'All Resistances +50', 'Magic Damage Reduced by 10'],
    },
  ],
})

/** set shield whose own bonuses name the piece they ask for: they have no number of pieces */
export const NAMED_PIECES = referenceItem({
  key: 'set:0',
  name: "Civerb's Ward",
  baseName: 'Large Shield',
  code: 'lrg',
  category: 'shld',
  categoryLabel: 'Shields',
  quality: 'set',
  qualityLabel: 'Set',
  tier: 'normal',
  uniqueId: null,
  setItemId: 0,
  setKey: "Civerb's Vestments",
  invWidth: 2,
  levelReq: 9,
  strengthReq: 34,
  defense: { min: 12, max: 14 },
  maxDurability: 24,
  properties: [{ text: '15% Increased Chance of Blocking' }, { text: '+15 Defense' }],
  setBonuses: [
    {
      own: true,
      full: false,
      lines: ["+(21-22) to Mana (with Civerb's Icon)", "Poison Resist +(25-26)% (with Civerb's Cudgel)"],
    },
    { own: false, pieces: 2, full: false, lines: ['Fire Resist +25%'] },
    {
      own: false,
      full: true,
      lines: [
        '25% Bonus to Attack Rating',
        '+200% Damage to Undead',
        '+50 Defense',
        '+15 to Strength',
        'Lightning Resist +25%',
      ],
    },
  ],
})

/** unique with a property that could not be described */
export const PARTLY_DESCRIBED = referenceItem({
  key: 'unique:182',
  name: "Grim's Burning Dead",
  baseName: 'Grim Scythe',
  code: '9wc',
  tier: 'exceptional',
  uniqueId: 182,
  invWidth: 2,
  invHeight: 4,
  levelReq: 45,
  strengthReq: 70,
  dexterityReq: 70,
  twoHandDamage: { min: 30, max: 70 },
  maxDurability: 55,
  properties: [
    { text: '+4 to Necromancer Skill Levels' },
    { text: '+(140-180)% Enhanced Damage', min: 140, max: 180 },
    { text: '-50% Target Defense' },
    { text: '+(200-250) to Attack Rating', min: 200, max: 250 },
    { text: 'Adds 131-232 fire damage' },
    { text: '+(3-5) to Fire Golem (Necromancer Only)', min: 3, max: 5 },
    { text: '+20% Enhanced Defense' },
    { text: 'Fire Resist +45%' },
    { text: 'Attacker Takes Damage of 8' },
    { text: 'Requirements -50%' },
  ],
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
  properties: [
    { text: 'Indestructible' },
    { text: '+(150-250)% Enhanced Damage', min: 150, max: 250 },
    { text: '+2.5 to Maximum Damage Per Level' },
    { text: '50% Bonus to Attack Rating' },
    { text: '+20 to all Attributes' },
    { text: '+80 to Life' },
  ],
})

/** throwing weapon of one class: its damage in hand and when thrown */
export const THROWN_WEAPON = referenceItem({
  key: 'unique:281',
  name: "Titan's Revenge",
  baseName: 'Ceremonial Javelin',
  code: 'ama',
  tier: 'exceptional',
  uniqueId: 281,
  requiredClass: { id: 0, name: 'Amazon' },
  levelReq: 42,
  strengthReq: 25,
  dexterityReq: 109,
  oneHandDamage: { min: 18, max: 35 },
  throwDamage: { min: 18, max: 54 },
  maxDurability: 6,
  properties: [
    { text: '+2 to Javelin and Spear Skills (Amazon Only)' },
    { text: '+2 to Amazon Skill Levels' },
    { text: '+30% Faster Run/Walk' },
    { text: '+(150-200)% Enhanced Damage', min: 150, max: 200 },
    { text: 'Adds 25-50 damage' },
    { text: '(5-9)% Life stolen per hit', min: 5, max: 9 },
    { text: '+20 to Strength' },
    { text: '+20 to Dexterity' },
    { text: 'Increased Stack Size' },
    { text: 'Replenishes quantity' },
  ],
})

/** weapon always ethereal, and indestructible: its damage is the one of an ethereal item */
export const ETHEREAL = referenceItem({
  key: 'unique:324',
  name: 'Ethereal Edge',
  baseName: 'Silver-edged Axe',
  code: '7ba',
  tier: 'elite',
  uniqueId: 324,
  invWidth: 2,
  levelReq: 74,
  strengthReq: 156,
  dexterityReq: 55,
  twoHandDamage: { min: 93, max: 165 },
  ethereal: true,
  properties: [
    { text: 'Indestructible' },
    { text: '+40% Increased Attack Speed' },
    { text: '+(220-260)% Enhanced Damage', min: 220, max: 260 },
    { text: '+2 to Maximum Damage Per Level' },
    { text: '+(270-350) to Attack Rating', min: 270, max: 350 },
    { text: '+(150-200)% Damage to Demons', min: 150, max: 200 },
    { text: '+(10-12) Fire Absorb', min: 10, max: 12 },
    { text: '+(5-10) Life after each Demon Kill', min: 5, max: 10 },
  ],
})
