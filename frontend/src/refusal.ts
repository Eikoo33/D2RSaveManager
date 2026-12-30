import type { Ref } from 'vue'

/**
 * Runs an action whose refusal is shown in its window, until the next action: clears the last refusal, then keeps the
 * message of the new one. True if the action succeeded.
 */
export async function keepRefusal(refusal: Ref<string | null>, action: () => Promise<unknown>): Promise<boolean> {
  refusal.value = null
  try {
    await action()
    return true
  } catch (e) {
    refusal.value = (e as Error).message
    return false
  }
}
