/**
 * Character classes: images and colours, by class identifier (independent of the language).
 * Index of the classes of the game: Amazon, Sorceress, Necromancer, Paladin, Barbarian, Druid, Assassin, Warlock.
 */

/**
 * colour of each class (character name, portrait border, icon of the grand charms), one hue per class: Amazon gold,
 * Sorceress blue, Necromancer green, Paladin ivory, Barbarian orange, Druid turquoise, Assassin purple, Warlock the
 * red of the game (`--game-red`)
 */
export const CLASS_COLOR = [
  '#d9b04e',
  '#6fa8ff',
  '#9bd17a',
  '#f3e7c4',
  '#e8894f',
  '#4fc4b0',
  '#c58ae6',
  'var(--game-red)',
]

/** colour of the name of a character by class (gold by default, unknown class) */
export function classColor(classId: number): string {
  return CLASS_COLOR[classId] ?? 'var(--gold)'
}

// images of the classes, bundled in the build: src/assets/classes/<class>.(svg|png|webp|jpg)
// a class without an image shows the first two letters of its name
const CLASS_FILES = ['amazon', 'sorceress', 'necromancer', 'paladin', 'barbarian', 'druid', 'assassin', 'warlock']
const classImages = import.meta.glob<string>('./assets/classes/*.{svg,png,webp,jpg,jpeg}', {
  eager: true,
  import: 'default',
})
export const CLASS_IMAGE: (string | undefined)[] = CLASS_FILES.map(
  (name) =>
    Object.entries(classImages).find(([path]) => path.split('/').pop()!.replace(/\.\w+$/, '') === name)?.[1],
)
