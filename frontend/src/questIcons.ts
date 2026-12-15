/**
 * Icônes des quêtes (src/assets/quests/<id>.png, intégrées au build), nommées par l'identifiant de la quête de l'API
 * (`a1q1` … `a5q6`, ordre de la sauvegarde).
 */
const QUEST_IMAGES = Object.fromEntries(
  Object.entries(import.meta.glob<string>('./assets/quests/*.png', { eager: true, import: 'default' })).map(
    ([path, url]) => [path.split('/').pop()!.replace(/\.png$/, ''), url],
  ),
)

/** image de la quête (`a1q1`…), undefined si aucune */
export const questIcon = (id: string): string | undefined => QUEST_IMAGES[id]
