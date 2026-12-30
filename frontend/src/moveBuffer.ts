import { onMounted, onUnmounted, reactive, watch } from 'vue'
import { createAnswerOrder } from './answerOrder'
import { api, type BufferedItem, type BufferReference, type BufferView, type ItemRecord, type UnverifiedBufferItem } from './api'
import { t } from './i18n'
import { isPickable } from './selection'
import { store, toast, toastError } from './store'

/** the tray of the buffer alone: paths of a 24 × 24 viewBox */
export const BUFFER_TRAY = ['M4 13v6h16v-6', 'M4 13h4.5l1.5 2.5h4l1.5-2.5H20']
/** pictogram of the buffer (its tray, that an arrow enters), for its buttons and its mark */
export const BUFFER_ICON = [...BUFFER_TRAY, 'M12 3v9', 'M8.5 8.5 12 12l3.5-3.5']

/** message of the panel of the buffer, kept until the user closes it */
export interface BufferNotice {
  /** key against duplicates: `removed|<name>|<reason>` or `unverified|<reference>` */
  key: string
  kind: 'removed' | 'unverified'
  name: string
  /** removed item: the reason given by the backend */
  message?: string
  /**
   * unverified reference: the unreadable file, and the reference that the message lets the user remove from the buffer
   */
  file?: string
  reference?: BufferReference
}

/**
 * Move buffer, shared by the panel of the Transfer tab, the tiles of the items and the rows of the sheets and of the
 * Items tab (button and mark of the buffer). The buffer is independent of the selection of "Move to…". Each route of
 * the buffer returns the whole view read again by the backend: it replaces the items and the unverified references, and
 * adds its messages to the ones still open, without duplicates. The messages stay until they are closed.
 */
export const moveBuffer = reactive({
  entries: [] as BufferedItem[],
  unverified: [] as UnverifiedBufferItem[],
  notices: [] as BufferNotice[],
  loadError: null as string | null,
})

const order = createAnswerOrder()

/** adds messages to the ones still open; a message still open (same key) is not repeated */
function addNotices(notices: BufferNotice[]) {
  for (const n of notices) if (!moveBuffer.notices.some((o) => o.key === n.key)) moveBuffer.notices.push(n)
}
const removedNotices = ({ removed }: BufferView): BufferNotice[] =>
  removed.map((r) => ({ key: `removed|${r.name}|${r.reason}`, kind: 'removed', name: r.name, message: r.message }))

function applyView(view: BufferView) {
  moveBuffer.entries = view.entries
  moveBuffer.unverified = view.unverified
  addNotices([
    ...removedNotices(view),
    ...view.unverified.map((u) => ({
      key: `unverified|${u.reference}`,
      kind: 'unverified' as const,
      name: u.name,
      file: u.file,
      reference: u.reference,
    })),
  ])
}

/** applies the view that a change has returned (routes of the buffer, or favourite list put in the buffer) */
export function showBuffer(view: BufferView): void {
  order.show()
  applyView(view)
}

/**
 * reads the buffer; a failure is kept until the next successful reading. An answer or a failure older than the buffer
 * shown is dropped, but for the items removed: the backend tells them once
 */
export async function readBuffer(): Promise<void> {
  const reading = order.ask()
  try {
    const view = await api.buffer()
    if (order.isLate(reading)) return addNotices(removedNotices(view))
    order.show(reading)
    applyView(view)
    moveBuffer.loadError = null
  } catch (e) {
    if (!order.isLate(reading)) moveBuffer.loadError = (e as Error).message
  }
}

/** puts the item in the buffer (drop on the panel of the buffer); returns the refusal, which names the item, or null */
export async function putInBuffer(item: { id: string; name: string }): Promise<string | null> {
  try {
    showBuffer(await api.addToBuffer(item.id))
    return null
  } catch (e) {
    return t('itemMove.refused', { name: item.name, message: (e as Error).message })
  }
}

/** closes a message */
export function closeNotice(key: string): void {
  moveBuffer.notices = moveBuffer.notices.filter((n) => n.key !== key)
}

/** removes a reference from the buffer (the item stays in its save) and closes its message if it has one */
export async function takeOutOfBuffer(reference: BufferReference): Promise<void> {
  showBuffer(await api.removeFromBuffer(reference))
  closeNotice(`unverified|${reference}`)
}

/**
 * empties the buffer; the messages of the unverified references no longer have a purpose, the ones of the removed items
 * stay
 */
export async function emptyBuffer(): Promise<void> {
  showBuffer(await api.clearBuffer())
  moveBuffer.notices = moveBuffer.notices.filter((n) => n.kind !== 'unverified')
}

/** item of the buffer that has this id (the id of the item where it is now) */
export function bufferEntryOf(itemId: string): BufferedItem | undefined {
  return moveBuffer.entries.find((e) => e.itemId === itemId)
}

/** the buffer accepts the item: a place that the selection takes, and never a compact item (it stays in its file) */
export const isBufferable = (item: ItemRecord) => isPickable(item) && !item.compact

/**
 * Puts the item in the buffer, or removes it if it is there; true when it entered the buffer. A refusal is thrown: its
 * message names the item. The selection is not touched.
 */
export async function changeBuffer(item: ItemRecord): Promise<boolean> {
  const entry = bufferEntryOf(item.id)
  try {
    if (entry) await takeOutOfBuffer(entry.reference)
    else showBuffer(await api.addToBuffer(item.id))
    return !entry
  } catch (e) {
    throw new Error(t('itemMove.refused', { name: item.item.name, message: (e as Error).message }))
  }
}

/**
 * Button of the buffer on a row: a toast confirms an item put in the buffer; an item removed has none, since its mark
 * disappears. A refusal is an error toast.
 */
export async function toggleBuffer(item: ItemRecord): Promise<void> {
  try {
    if (await changeBuffer(item)) toast(t('buffer.putOne', { name: item.item.name }))
  } catch (e) {
    toastError(e)
  }
}

/** number of open views that show the buffer */
let followers = 0
// a single reading per change of the saves, however many views are open
watch(
  () => store.revision,
  () => {
    if (followers > 0) void readBuffer()
  },
)

/** view that shows the buffer (panel, button, marks): it reads the buffer when it opens, then follows it */
export function followBuffer(): void {
  onMounted(() => {
    followers++
    void readBuffer()
  })
  onUnmounted(() => followers--)
}
