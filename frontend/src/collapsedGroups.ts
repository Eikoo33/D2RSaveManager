import { ref, watch } from 'vue'

/**
 * groupes repliés d'une fiche (titre et nombre d'objets seulement), partagés par la fiche de personnage et celle du
 * coffre partagé. Le choix est mémorisé dans le navigateur sous la clé `key()` ; sans choix retenu (ou si la valeur
 * est illisible), les groupes `defaults()` sont repliés. Un changement de clé reprend le choix retenu sous la
 * nouvelle clé. Les groupes repliés peuvent aussi être remplacés d'un coup (`setCollapsed`, comme un choix à la
 * main). Un groupe peut être ouvert de force pour montrer un objet demandé (non mémorisé), et pendant une recherche
 * (`searching()`) tous les groupes sont dépliés.
 */
export function useCollapsedGroups(key: () => string, defaults: () => string[], searching: () => boolean) {
  function load(): Set<string> {
    try {
      const saved = JSON.parse(localStorage.getItem(key()) ?? 'null')
      if (Array.isArray(saved)) return new Set(saved.filter((k): k is string => typeof k === 'string'))
    } catch {
      // valeur illisible : défaut
    }
    return new Set(defaults())
  }
  const collapsed = ref(load())
  watch(key, () => (collapsed.value = load()))

  /** groupes dépliés pour montrer l'objet demandé, même s'ils sont repliés par défaut (non mémorisé) */
  const forcedOpen = ref(new Set<string>())
  function forceOpen(group: string) {
    forcedOpen.value = new Set([...forcedOpen.value, group])
  }
  function clearForced() {
    forcedOpen.value = new Set()
  }

  function toggle(group: string) {
    if (forcedOpen.value.has(group)) {
      const forced = new Set(forcedOpen.value)
      forced.delete(group)
      forcedOpen.value = forced
      // groupe replié par défaut et ouvert de force : le clic le replie
      if (collapsed.value.has(group)) return
    }
    const next = new Set(collapsed.value)
    if (!next.delete(group)) next.add(group)
    remember(next)
  }

  /** replie exactement `groups` et déplie tous les autres (« tout replier », « tout déplier »), comme à la main */
  function setCollapsed(groups: string[]) {
    clearForced()
    remember(new Set(groups))
  }

  function remember(next: Set<string>) {
    collapsed.value = next
    localStorage.setItem(key(), JSON.stringify([...next]))
  }

  const isCollapsed = (group: string) =>
    !searching() && collapsed.value.has(group) && !forcedOpen.value.has(group)

  return { isCollapsed, toggle, setCollapsed, forceOpen, clearForced }
}
