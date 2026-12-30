import { reactive } from 'vue'
import { api, type CatalogueMatch, type ItemPage } from './api'

/** rows asked: the list is for a quick look above the game, a more precise text gives the others */
const PAGE_SIZE = 100
/** entries of the catalogue whose rows are read apart, when they are after the first page */
const MAX_NAMED = 5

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
   * key of the chosen line: the one of a row (`ItemGroup.key`), or the one of an entry without a row (`referenceId`).
   * It stays chosen as long as the panel shows it, and through a failed search
   */
  selected: null as string | null,
  /**
   * answer to the last search: null while the text is blank or a command, before the first answer and after a failure
   */
  results: null as ItemPage | null,
  /** text of the last search answered: after a keystroke, the rows are still the ones of this text for a while */
  answered: '',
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

/** text of the field for a list of another tab, which it filters: a command filters nothing */
export function listFilter(): string {
  const q = overlaySearch.q.trim()
  return isCommand(q) ? '' : q
}

/**
 * true when a word of a search names something to find. An exclusion (`-word`), alone or as an alternative (`a|-b`),
 * names nearly the whole catalogue
 */
const namesSomething = (q: string) => q.match(/(?:"[^"]*"?|\S)+/g)!.some((word) => !/(^|\|)-/.test(word))

/** an answer and why it failed: `none` in its place then */
const settled = <T>(answer: PromiseSettledResult<T>, none: T): [T, string] =>
  answer.status === 'fulfilled' ? [answer.value, ''] : [none, (answer.reason as Error).message]

const askItems = (q: string) =>
  api.items({ q, ...QUICK_FILTERS[overlaySearch.filter], page: 0, size: PAGE_SIZE })

/**
 * Rows of these entries that the text finds. The name goes first: the text may end with a quote left open. A failure
 * gives none
 */
async function rowsNamed(entries: CatalogueMatch[], q: string) {
  const asked = entries.map(async ({ key, name }) => {
    const { entries: found } = await askItems(`"${name}" ${q}`)
    return found.filter(({ catalogueKey }) => catalogueKey === key)
  })
  return (await Promise.allSettled(asked)).flatMap((answer) => settled(answer, [])[0])
}

/**
 * Searches the text, under the filter, with the engine of the Items tab, and the entries of the catalogue that it
 * names. Both answers show together: the list never moves under the mouse. A blank text or a command searches nothing.
 * When the search finds more rows than a page, the ones of the first entries named are read apart and come first; an
 * owned entry whose rows are still missing is left out, like the rows after the page.
 */
export async function searchOverlay() {
  const id = ++requestId
  const q = overlaySearch.q.trim()
  let [results, error]: [ItemPage | null, string] = [null, '']
  let [catalogue, catalogueError]: [CatalogueMatch[], string] = [[], '']
  if (q && !isCommand(q)) {
    const kinds = CATALOGUE_KINDS[overlaySearch.filter]
    const [items, matches] = await Promise.allSettled([
      askItems(q),
      kinds.length && namesSomething(q) ? api.catalogue(q) : [],
    ])
    ;[results, error] = settled<ItemPage | null>(items, null)
    ;[catalogue, catalogueError] = settled(matches, [])
    catalogue = catalogue.filter(({ kind }) => kinds.includes(kind))
  }
  if (id !== requestId) return
  if (results && results.entryTotal > results.entries.length) {
    const shown = new Set(results.entries.map((group) => group.catalogueKey))
    const isCut = ({ key, copyCount, socketedCount }: CatalogueMatch) => copyCount > socketedCount && !shown.has(key)
    const named = await rowsNamed(catalogue.filter(isCut).slice(0, MAX_NAMED), q)
    if (id !== requestId) return
    for (const { catalogueKey } of named) shown.add(catalogueKey)
    catalogue = catalogue.filter((entry) => !isCut(entry))
    results = { ...results, entries: [...named, ...results.entries] }
  }
  Object.assign(overlaySearch, { results, answered: q, error, catalogue, catalogueError })
}
