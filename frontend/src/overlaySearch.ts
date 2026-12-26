import { reactive } from 'vue'
import { api, type CatalogueMatch, type ItemPage } from './api'

/** rows asked: the list is for a quick look above the game, a more precise text gives the others */
const PAGE_SIZE = 100

/**
 * Quick filters, in the order of the panel, with what each one asks the search. A base is a weapon or a piece of
 * armour: the runes and the gems have the quality `normal` too.
 */
export const QUICK_FILTERS = {
  all: {},
  unique: { quality: 'unique' },
  set: { quality: 'set' },
  runeword: { quality: 'runeword' },
  magicRare: { quality: 'rare,magic', sort: 'quality' },
  bases: { quality: 'superior,normal,inferior', category: 'weap,tors,helm,shld,glov,boot,belt', sort: 'quality' },
}
export type QuickFilter = keyof typeof QUICK_FILTERS

/** entries of the catalogue that each quick filter keeps: it holds no magic nor rare item, and no base */
const CATALOGUE_KINDS: Record<QuickFilter, CatalogueMatch['kind'][]> = {
  all: ['unique', 'setItem', 'runeword', 'rune'],
  unique: ['unique'],
  set: ['setItem'],
  runeword: ['runeword'],
  magicRare: [],
  bases: [],
}

/**
 * Search of the panel of the overlay. It lives as long as the page, not as the panel: the text, the
 * filter and the results are still there when the panel shows again.
 */
export const overlaySearch = reactive({
  q: '',
  filter: 'all' as QuickFilter,
  /**
   * key of the chosen row (`ItemGroup.key`): it stays chosen as long as the results hold it, and through a failed
   * search
   */
  selected: null as string | null,
  /**
   * answer to the last search: null while the text is blank or a command, before the first answer and after a failure
   */
  results: null as ItemPage | null,
  /** why the last search failed, empty when it did not */
  error: '',
  /** entries of the catalogue that the last search names, owned or not: whether the player has them */
  catalogue: [] as CatalogueMatch[],
  /** why the entries of the catalogue could not be read, empty when they were: the results are there all the same */
  catalogueError: '',
})

let requestId = 0

/** true when a text, without its outer spaces, is a command and not a search */
export const isCommand = (text: string) => text.startsWith('/')

/**
 * true when a word of a search names something to find. An exclusion (`-word`), alone or as an alternative (`a|-b`),
 * names nearly the whole catalogue
 */
const namesSomething = (q: string) => q.match(/(?:"[^"]*"?|\S)+/g)!.some((word) => !/(^|\|)-/.test(word))

/** an answer and why it failed: `none` in its place then */
const settled = <T>(answer: PromiseSettledResult<T>, none: T): [T, string] =>
  answer.status === 'fulfilled' ? [answer.value, ''] : [none, (answer.reason as Error).message]

/**
 * Searches the text, under the filter, with the engine of the Items tab, and the entries of the catalogue that it
 * names. Both answers show together: the list never moves under the mouse. A blank text or a command searches nothing.
 */
export async function searchOverlay() {
  const id = ++requestId
  const q = overlaySearch.q.trim()
  let [results, error]: [ItemPage | null, string] = [null, '']
  let [catalogue, catalogueError]: [CatalogueMatch[], string] = [[], '']
  if (q && !isCommand(q)) {
    const kinds = CATALOGUE_KINDS[overlaySearch.filter]
    const [items, matches] = await Promise.allSettled([
      api.items({ q, ...QUICK_FILTERS[overlaySearch.filter], page: 0, size: PAGE_SIZE }),
      kinds.length && namesSomething(q) ? api.catalogue(q) : [],
    ])
    ;[results, error] = settled<ItemPage | null>(items, null)
    ;[catalogue, catalogueError] = settled(matches, [])
    catalogue = catalogue.filter(({ kind }) => kinds.includes(kind))
  }
  if (id !== requestId) return
  Object.assign(overlaySearch, { results, error, catalogue, catalogueError })
  if (!error && !results?.entries.some((g) => g.key === overlaySearch.selected)) overlaySearch.selected = null
}
