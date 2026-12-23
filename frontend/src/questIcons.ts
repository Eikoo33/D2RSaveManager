/**
 * Icons of the quests (src/assets/quests/<id>.png, bundled in the build), named by the identifier of the quest in the
 * API (`a1q1` … `a5q6`, order of the save).
 */
const QUEST_IMAGES = Object.fromEntries(
  Object.entries(import.meta.glob<string>('./assets/quests/*.png', { eager: true, import: 'default' })).map(
    ([path, url]) => [path.split('/').pop()!.replace(/\.png$/, ''), url],
  ),
)

/** image of the quest (`a1q1`…), undefined if there is none */
export const questIcon = (id: string): string | undefined => QUEST_IMAGES[id]
