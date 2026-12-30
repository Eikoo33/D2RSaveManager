import { vi } from 'vitest'

/**
 * Stands for the `IntersectionObserver` of the browser, which happy-dom has without ever calling it, until
 * `vi.unstubAllGlobals()`. As in the browser, an observer never says twice the same thing. Two ways to tell it where
 * its target is:
 * - `isInside(target, options)` tells whether the root shows the target. The observer is told soon after it starts to
 *   look at it, then each time this changes: `nextFrame` looks at the targets again;
 * - without `isInside`, `seen(isIntersecting)` tells every observer that its target has come into view, or has left it.
 * `observers` is the number of observers that still look at a target.
 */
export function stubIntersectionObserver(isInside?: (target: Element, options: IntersectionObserverInit) => boolean) {
  /** what each observer hears when it is told where its target is: here, or where `isInside` finds it */
  const looks = new Set<(told?: boolean) => void>()
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      private look?: () => void
      private readonly tell: IntersectionObserverCallback
      private readonly options: IntersectionObserverInit
      constructor(tell: IntersectionObserverCallback, options: IntersectionObserverInit) {
        this.tell = tell
        this.options = options
      }
      observe(target: Element) {
        let last: boolean | undefined
        const look = (isIntersecting = isInside?.(target, this.options)) => {
          if (!looks.has(look) || isIntersecting === last) return
          last = isIntersecting
          this.tell([{ target, isIntersecting } as unknown as IntersectionObserverEntry], this as never)
        }
        this.look = look
        looks.add(look)
        queueMicrotask(look)
      }
      disconnect() {
        looks.delete(this.look!)
      }
    },
  )
  return {
    nextFrame: () => [...looks].forEach((look) => look()),
    seen: (isIntersecting = true) => [...looks].forEach((look) => look(isIntersecting)),
    observers: () => looks.size,
  }
}
