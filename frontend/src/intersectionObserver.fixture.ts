import { vi } from 'vitest'

/**
 * Stands for the `IntersectionObserver` of the browser, which happy-dom does not have, until `vi.unstubAllGlobals()`:
 * `seen(isIntersecting)` tells every observer that its element has come into view, or has left it. Like in a browser,
 * an observer that has already said it does not say it again. `count` is the number of elements still watched.
 */
export function stubIntersectionObserver() {
  const observed = new Map<object, { told?: boolean; tell: (entries: { isIntersecting: boolean }[]) => void }>()
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      constructor(private readonly tell: (entries: { isIntersecting: boolean }[]) => void) {}
      observe() {
        observed.set(this, { tell: this.tell })
      }
      disconnect() {
        observed.delete(this)
      }
    },
  )
  return {
    seen(isIntersecting = true) {
      for (const observer of [...observed.values()].filter(({ told }) => told !== isIntersecting)) {
        observer.told = isIntersecting
        observer.tell([{ isIntersecting }])
      }
    },
    count: () => observed.size,
  }
}
