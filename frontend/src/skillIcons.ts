/**
 * Icons of the skills (src/assets/skills/<skill>.(svg|png|webp|jpg), bundled in the build), named by the identifier of
 * the skill (`skill` column of skills.txt) in lower case and without spaces.
 */
const SKILL_IMAGES = Object.fromEntries(
  Object.entries(
    import.meta.glob<string>('./assets/skills/*.{svg,png,webp,jpg,jpeg}', { eager: true, import: 'default' }),
  ).map(([path, url]) => [path.split('/').pop()!.replace(/\.\w+$/, ''), url]),
)

/** image of the named skill ("Holy Freeze"…), undefined if there is none */
export const skillIcon = (skill: string): string | undefined => SKILL_IMAGES[skill.toLowerCase().replace(/\s+/g, '')]

/** pictograms of the skills that have no image, drawn by the project (viewBox 0 0 24 24, stroke), by the same name */
const SKILL_PATHS: Record<string, string[]> = {
  // a sword that strikes
  attack: ['M19 3 h2 v2 l-10 10 -2 -2 Z', 'M6 12 l6 6', 'M8 16 l-4 4', 'M4 9 a11 11 0 0 1 6 -6'],
  // a javelin that flies to the right, then to the left
  throw: ['M8 16 L20 4', 'M14.5 4 h5.5 v5.5', 'M3 12 h5', 'M5 20 h6', 'M8 16 l-3 0'],
  lefthandthrow: ['M16 16 L4 4', 'M9.5 4 h-5.5 v5.5', 'M21 12 h-5', 'M19 20 h-6', 'M16 16 l3 0'],
}

/** paths of the pictogram of a skill, undefined if there is none */
export const skillPaths = (skill: string): string[] | undefined => SKILL_PATHS[skill]
