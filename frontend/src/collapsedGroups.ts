import { ref, watch } from 'vue'

/**
 * collapsed groups of a sheet (title and number of items only), shared by the character sheet and the shared stash
 * sheet. The choice is remembered in the browser under the key `key()`. Without a remembered choice (or if the value is
 * unreadable), the groups `defaults()` are collapsed. A change of key takes the choice remembered under the new key.
 * The collapsed groups can also be replaced at once (`setCollapsed`, like a choice made by hand). A group can be forced
 * open to show a requested item (not remembered). During a search (`searching()`), all the groups are expanded.
 */
export function useCollapsedGroups(key: () => string, defaults: () => string[], searching: () => boolean) {
  function load(): Set<string> {
    try {
      const saved = JSON.parse(localStorage.getItem(key()) ?? 'null')
      if (Array.isArray(saved)) return new Set(saved.filter((k): k is string => typeof k === 'string'))
    } catch {
      // unreadable value: default
    }
    return new Set(defaults())
  }
  const collapsed = ref(load())
  watch(key, () => (collapsed.value = load()))

  /** groups expanded to show the requested item, even if they are collapsed by default (not remembered) */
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
      // group collapsed by default and forced open: the click collapses it
      if (collapsed.value.has(group)) return
    }
    const next = new Set(collapsed.value)
    if (!next.delete(group)) next.add(group)
    remember(next)
  }

  /** collapses exactly `groups` and expands all the others ("Collapse all", "Expand all"), as by hand */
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
