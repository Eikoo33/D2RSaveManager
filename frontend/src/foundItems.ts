import { onActivated, onDeactivated, onMounted, onUnmounted, shallowReactive, watch } from 'vue'
import { createAnswerOrder } from './answerOrder'
import { api } from './api'
import { itemLang, type Key, t } from './i18n'
import { store } from './store'

/**
 * Items that the text of a field finds, for a list that shows only them. The backend finds them, like the Items tab.
 * Shared by the overlay (spare copies, copies better than a worn one, lists) and by the Transfer tab:
 * - `followFoundItems(text)`, in the `setup` of the view: asks for them while it shows;
 * - `foundItems`: the last answer. What the view shows or counts comes from it, never from the text of the field;
 * - `isFound(id)`: tells whether the list shows a copy;
 * - `emptyText(list, none)`: what the list says when it shows no row.
 */
export const foundItems = shallowReactive({
  /** text of the answer shown, empty when the list is not filtered */
  text: '',
  /** `ItemRecord.id` of the copies that it finds, null when the list is not filtered */
  ids: null as ReadonlySet<string> | null,
  /** the view has opened with a text whose first answer is still to come: it has no row to show meanwhile */
  awaited: false,
  /** why the last reading failed, null when it succeeded. The rows stay */
  error: null as string | null,
})

export const isFound = (id: string) => !foundItems.awaited && (foundItems.ids?.has(id) ?? true)

/** what a list without a row says: the first answer is awaited, the text finds nothing in it, or it holds nothing */
export function emptyText(list: readonly unknown[], none: Key): string {
  if (foundItems.awaited) return t('loading')
  return t(list.length ? 'items.none' : none)
}

/** what the last reading depends on, null after a failure */
let read: string | null = null
const order = createAnswerOrder()

/** To call in the `setup` of the view that shows the list, one at a time. A view behind another one asks nothing. */
export function followFoundItems(text: () => string): void {
  const wanted = () => text().trim()
  let shown = false

  async function readWhenNeeded() {
    const q = wanted()
    const version = `${store.revision} ${itemLang.value} ${q}`
    if (!shown || read === version) return
    read = version
    const reading = order.ask()
    let answer: Partial<typeof foundItems>
    try {
      answer = { text: q, ids: q ? new Set(await api.itemIds(q)) : null, error: null }
    } catch (e) {
      answer = { error: (e as Error).message }
    }
    if (order.isLate(reading)) return
    order.show(reading)
    if (answer.error) read = null
    Object.assign(foundItems, answer, { awaited: false })
  }

  const show = () => {
    shown = true
    // the rows of another text have never shown here
    if (foundItems.text !== wanted()) Object.assign(foundItems, { text: '', ids: null, awaited: wanted() !== '' })
    void readWhenNeeded()
  }
  const hide = () => void (shown = false)
  onMounted(show)
  onActivated(show)
  onUnmounted(hide)
  onDeactivated(hide)

  let timer: number | undefined
  watch(wanted, (q) => {
    clearTimeout(timer)
    if (q) timer = window.setTimeout(readWhenNeeded, 220)
    else void readWhenNeeded()
  })
  // a new status is the next try after a failure
  watch([() => store.revision, () => store.status], readWhenNeeded)
}
