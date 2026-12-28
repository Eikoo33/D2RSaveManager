import { computed, onActivated, onDeactivated, onMounted, onUnmounted, reactive, shallowReactive, watch } from 'vue'
import { createAnswerOrder } from './answerOrder'
import { api, type DescribedItem, type ItemRecord, type RolledValue, type SpareItems } from './api'
import { foundItems, isFound } from './foundItems'
import { t, tCount, tItem } from './i18n'
import { bufferEntryOf, isBufferable, showBuffer } from './moveBuffer'
import { textOf } from './rolls'
import { store } from './store'

/**
 * Spare copies, the doubles that can be given away, and the stored copies better than a worn one. Shared by the overlay
 * (tab Mules) and by the Transfer tab:
 * - `followSpareCopies()`, in the `setup` of the view: reads them while it shows;
 * - `spareCopies`: what is read;
 * - `shownSpare`, `shownBetter`: the rows of both lists that the text of the field finds (`foundItems`);
 * - `spareTitle()`: the title of the spare copies, with the cells that the rows shown free;
 * - `differentValues(one, other)`: the values to show when two copies are compared;
 * - `spareToBuffer()`: puts the spare copies shown in the buffer; `toBufferText()` is the text of its button,
 *   `spareSending` follows it, `outcomeLines` writes its result.
 */
export const spareCopies = shallowReactive({
  /** null before the first answer. Kept until the next one, as long as the page */
  lists: null as SpareItems | null,
  /** why the last reading failed, null when it succeeded */
  error: null as string | null,
})

/** a view shows them: nothing is read without it */
let shown = false
/** what the last reading depends on, null after a failure */
let read: string | null = null
const order = createAnswerOrder()

/** the saves, and the pattern that says which characters are mules */
const version = () => `${store.revision} ${store.status?.muleRegex}`

async function readWhenNeeded() {
  if (!shown || read === version()) return
  read = version()
  const reading = order.ask()
  try {
    const lists = await api.spare()
    if (order.isLate(reading)) return
    order.show(reading)
    Object.assign(spareCopies, { lists, error: null })
  } catch (e) {
    if (order.isLate(reading)) return
    order.show(reading)
    spareCopies.error = (e as Error).message
    read = null
  }
}

/** To call in the `setup` of the view that shows them, one at a time. A view kept behind another one reads nothing. */
export function followSpareCopies(): void {
  const show = () => {
    shown = true
    void readWhenNeeded()
  }
  const hide = () => void (shown = false)
  onMounted(show)
  onActivated(show)
  onUnmounted(hide)
  onDeactivated(hide)
  // a new status is the next try after a failure
  watch([() => store.revision, () => store.status], readWhenNeeded)
}

/** the spare copies shown */
export const shownSpare = computed(() => (spareCopies.lists?.spare ?? []).filter(({ copy }) => isFound(copy.id)))
/** the pairs shown: the text searches the stored copy, the one of the row */
export const shownBetter = computed(() => (spareCopies.lists?.better ?? []).filter(({ stored }) => isFound(stored.id)))

/** title of the spare copies: a number only when there are cells to free, a copy worn by a mule takes none */
export function spareTitle(): string {
  const cells = shownSpare.value.reduce((sum, row) => sum + row.cells, 0)
  return cells ? tCount('spare.title', cells, { n: cells }) : t('transfer.tab.spare')
}

/**
 * The line of the card also counts what the socketed items add, and the comparison does not: the value alone is no
 * longer in the text of the line. The runes of a runeword are the runeword itself, the same on both copies.
 */
const countsSockets = (item: DescribedItem, text: string, value: number) =>
  !item.runeword && item.socketed.length > 0 && !new RegExp(`(?<!\\d)${Math.abs(value)}(?!\\d)`).test(text)

/** a value that tells two copies apart */
export interface ComparedValue extends Pick<RolledValue, 'line'> {
  /** list of the item that shows it, or its defense */
  place: 'defense' | RolledValue['place']
  value: number
  text: string
  /** the line of the card adds what the sockets give, `value` does not */
  bare: boolean
}

/** the values that the backend compares, in one order for every copy of an item: the defense, then the rolls */
export function comparedValues({ item }: ItemRecord): ComparedValue[] {
  const { defense, rolls = [] } = item
  return [
    ...(defense === null
      ? []
      : [{ place: 'defense' as const, value: defense, text: tItem('tip.defense', { n: defense }), bare: false }]),
    ...rolls
      .filter(({ place }) => place !== 'sockets')
      .map((roll) => {
        const [text, value] = [textOf(item, roll)!, roll.value!]
        return { place: roll.place, line: roll.line, value, text, bare: countsSockets(item, text, value) }
      }),
  ]
}

/** texts of the values that are not the same on two copies of an item: the ones of `one`, then the ones of `other` */
export function differentValues(one: ItemRecord, other: ItemRecord): [string[], string[]] {
  const [ones, others] = [comparedValues(one), comparedValues(other)]
  const differing = (values: typeof ones, against: typeof ones) => {
    const texts = values
      .filter(({ value }, i) => value !== against[i].value)
      .map(({ text, value, bare }) => (bare ? tItem('tip.withoutSocketed', { text, n: value }) : text))
    // a line can show two rolls, such as the two ends of a damage
    return [...new Set(texts)]
  }
  return [differing(ones, others), differing(others, ones)]
}

/** what became of the spare copies sent to the buffer */
export interface SpareOutcome {
  added: number
  /** already there before */
  already: number
  /** names of the copies that a reading made meanwhile no longer gives as spare */
  gone: string[]
  /** names of the refused copies, by reason */
  refused: Map<string, string[]>
}

/** last sending of the spare copies to the buffer. It goes on when its view closes */
export const spareSending = reactive({ running: false, outcome: null as SpareOutcome | null })

/** the copy is still spare: another reading may have come, where its id names another item */
const isStillSpare = ({ id, contentHash }: ItemRecord) =>
  spareCopies.lists!.spare.some(({ copy }) => copy.id === id && copy.contentHash === contentHash)

/** text of the button that sends them: "all" only when no text filters the rows */
export function toBufferText(): string {
  if (spareSending.running) return t('spare.sending')
  const { length } = shownSpare.value
  return foundItems.ids && length ? tCount('spare.toBufferShown', length, { n: length }) : t('spare.toBuffer')
}

/** puts the spare copies shown in the buffer, one after the other. A refusal does not stop the next ones */
export async function spareToBuffer(): Promise<void> {
  Object.assign(spareSending, { running: true, outcome: null })
  const outcome: SpareOutcome = { added: 0, already: 0, gone: [], refused: new Map() }
  const refuse = (reason: string, name: string) =>
    outcome.refused.set(reason, [...(outcome.refused.get(reason) ?? []), name])
  // the rows of the click: the text can change meanwhile
  for (const { copy } of shownSpare.value) {
    const { name } = copy.item
    if (bufferEntryOf(copy.id)) outcome.already++
    else if (!isStillSpare(copy)) outcome.gone.push(name)
    else if (!isBufferable(copy)) refuse(t('spare.notBufferable'), name)
    else {
      try {
        showBuffer(await api.addToBuffer(copy.id))
        outcome.added++
      } catch (e) {
        refuse((e as Error).message, name)
      }
    }
  }
  Object.assign(spareSending, { running: false, outcome })
}

/** the lines that tell the result of a sending: only what happened, each reason of a refusal once */
export function outcomeLines({ added, already, gone, refused }: SpareOutcome) {
  const lines: { kind: 'added' | 'already' | 'gone' | 'refused'; text: string }[] = []
  if (added) lines.push({ kind: 'added', text: tCount('spare.added', added, { n: added }) })
  if (already) lines.push({ kind: 'already', text: tCount('spare.already', already, { n: already }) })
  if (gone.length) lines.push({ kind: 'gone', text: t('spare.gone', { names: gone.join(', ') }) })
  for (const [reason, names] of refused) {
    lines.push({ kind: 'refused', text: t('spare.refused', { names: names.join(', '), reason }) })
  }
  return lines
}
