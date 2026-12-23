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
