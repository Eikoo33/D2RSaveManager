import { ref } from 'vue'

const KEY = 'd2r.overlay.recentSearches'
const MOST = 8

/** searches kept by the browser; none when it kept none, refuses, or holds a value that is not a list of texts */
function read(): string[] {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(KEY)!)
    if (Array.isArray(kept) && kept.every((text) => typeof text === 'string')) return kept
  } catch {
    // unreadable value, or storage refused
  }
  return []
}

/** last searches of the overlay on which the user acted, the newest first. The browser keeps them for the next start */
export const recentSearches = ref(read())

/** puts a search at the top of the recent ones. The same text in another case is the same search */
export function rememberSearch(text: string) {
  const search = text.trim()
  const others = recentSearches.value.filter((recent) => recent.toLowerCase() !== search.toLowerCase())
  recentSearches.value = [search, ...others].slice(0, MOST)
  try {
    localStorage.setItem(KEY, JSON.stringify(recentSearches.value))
  } catch {
    // storage refused: the list lasts as long as the page
  }
}
