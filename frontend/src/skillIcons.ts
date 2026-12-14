/**
 * Icônes des compétences (src/assets/skills/<compétence>.(svg|png|webp|jpg), intégrées au build), nommées par
 * l'identifiant de la compétence (colonne `skill` de skills.txt) en minuscules et sans espaces.
 */
const SKILL_IMAGES = Object.fromEntries(
  Object.entries(
    import.meta.glob<string>('./assets/skills/*.{svg,png,webp,jpg,jpeg}', { eager: true, import: 'default' }),
  ).map(([path, url]) => [path.split('/').pop()!.replace(/\.\w+$/, ''), url]),
)

/** image de la compétence nommée (« Holy Freeze »…), undefined si aucune */
export const skillIcon = (skill: string): string | undefined => SKILL_IMAGES[skill.toLowerCase().replace(/\s+/g, '')]
