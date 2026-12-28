import { vi } from 'vitest'

/**
 * Stands for the `ResizeObserver` of the browser, which happy-dom has without ever calling it, until
 * `vi.unstubAllGlobals()`: `resized` tells the observers of an element that its size has changed, `isObserved` tells
 * whether it still has one.
 */
export function stubResizeObserver() {
  const observed = new Map<ResizeObserver, { elements: Element[]; tell: () => void }>()
  vi.stubGlobal(
    'ResizeObserver',
    class {
      private readonly tell: () => void
      constructor(tell: () => void) {
        this.tell = tell
      }
      observe(el: Element) {
        const elements = observed.get(this as unknown as ResizeObserver)?.elements ?? []
        observed.set(this as unknown as ResizeObserver, { elements: [...elements, el], tell: this.tell })
      }
      unobserve(el: Element) {
        const own = observed.get(this as unknown as ResizeObserver)!
        own.elements = own.elements.filter((other) => other !== el)
      }
      disconnect() {
        observed.delete(this as unknown as ResizeObserver)
      }
    },
  )
  const observersOf = (el: Element) => [...observed.values()].filter((o) => o.elements.includes(el))
  return {
    resized: (el: Element) => observersOf(el).forEach((o) => o.tell()),
    isObserved: (el: Element) => observersOf(el).length > 0,
  }
}
