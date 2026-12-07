/**
 * Classes de personnage : images, teintes, abréviations, et reconnaissance d'une classe à son nom (en / fr).
 * Index des classes du jeu : Amazone, Sorcière, Nécromancien, Paladin, Barbare, Druide, Assassin, Démoniste.
 */

export const CLASS_ABBR = {
  en: ['Am', 'So', 'Ne', 'Pa', 'Ba', 'Dr', 'As', 'Wa'],
  fr: ['Am', 'So', 'Né', 'Pa', 'Ba', 'Dr', 'As', 'Dé'],
}
/**
 * couleur de chaque classe (nom du personnage, bordure du portrait, icône des charmes géants), une teinte par classe :
 * Amazone or, Sorcière bleu, Nécromancien vert, Paladin ivoire, Barbare orange, Druide turquoise, Assassin violet,
 * Démoniste rouge
 */
export const CLASS_COLOR = ['#d9b04e', '#6fa8ff', '#9bd17a', '#f3e7c4', '#e8894f', '#4fc4b0', '#c58ae6', '#e0574f']

/** couleur du nom d'un personnage selon sa classe (or par défaut, classe inconnue) */
export function classColor(classId: number): string {
  return CLASS_COLOR[classId] ?? 'var(--gold)'
}

// images des classes, embarquées dans le build : src/assets/classes/<classe>.(svg|png|webp|jpg)
// une classe sans image garde son abréviation
const CLASS_FILES = ['amazon', 'sorceress', 'necromancer', 'paladin', 'barbarian', 'druid', 'assassin', 'warlock']
const classImages = import.meta.glob<string>('./assets/classes/*.{svg,png,webp,jpg,jpeg}', {
  eager: true,
  import: 'default',
})
export const CLASS_IMAGE: (string | undefined)[] = CLASS_FILES.map(
  (name) =>
    Object.entries(classImages).find(([path]) => path.split('/').pop()!.replace(/\.\w+$/, '') === name)?.[1],
)

/** début du nom de chaque classe, sans accents, en anglais et en français */
const CLASS_NAMES: string[][] = [
  ['amazon'],
  ['sorcer', 'sorcier'],
  ['necroman'],
  ['paladin'],
  ['barbar'],
  ['druid'],
  ['assassin'],
  ['warlock', 'demonist'],
]

const norm = (s: string) =>
  s
    .normalize('NFD')
    .replace(/\p{M}+/gu, '')
    .toLowerCase()
    .trim()

/** index de la classe nommée (« Sorceress », « Sorcière »…), -1 si inconnue */
export function classIndexFromName(name: string): number {
  const n = norm(name)
  return CLASS_NAMES.findIndex((prefixes) => prefixes.some((p) => n.startsWith(p)))
}
