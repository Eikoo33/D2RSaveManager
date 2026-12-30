import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { t } from './i18n'
import { keepRefusal } from './refusal'
import { store } from './store'

/**
 * List that a view of the overlay shows and changes: a part of the view Lists, or the buffer beside the spare
 * copies. To call in its `setup`. `read` reads the list and never fails: `failures` gives why it could not be read, null
 * for each reading that succeeded.
 *
 * A card is a page of its own, and so is the application: nothing tells this page that they have changed the list. It is
 * read again when the saves change, at each status that the backend answers, and each time the window gets the keyboard.
 *
 * - `answered`: the first reading has ended;
 * - `errors`: what to write in red, each reason once;
 * - `act`: runs an action. Its refusal is kept until the next action or the next change of the saves. The list is then
 *   read again: another window may have changed it.
 */
export function useOverlayList(read: () => Promise<unknown>, failures: () => (string | null)[]) {
  const answered = ref(false)
  async function readList() {
    await read()
    answered.value = true
  }
  onMounted(() => {
    void readList()
    window.addEventListener('focus', readList)
  })
  onUnmounted(() => window.removeEventListener('focus', readList))
  watch([() => store.revision, () => store.status], readList)

  const refusal = ref<string | null>(null)
  watch(
    () => store.revision,
    () => (refusal.value = null),
  )
  const errors = computed(() => {
    const messages = [refusal.value, ...failures(), store.offline ? t('offline') : null]
    return new Set(messages.filter((message) => message !== null))
  })
  async function act(action: () => Promise<unknown>) {
    if (!(await keepRefusal(refusal, action))) void readList()
  }

  return { answered, errors, act }
}
