import { vi } from 'vitest'

/**
 * Stands for the `IntersectionObserver` of the browser, which happy-dom has without ever calling it, until
 * `vi.unstubAllGlobals()`. `isInside(target, options)` tells whether the root shows the target. As in the browser, an
 * observer is told where its target is soon after it starts to look at it, then each time this changes: `nextFrame`
 * looks at the targets again.
 */
export function stubIntersectionObserver(isInside: (target: Element, options: IntersectionObserverInit) => boolean) {
  const looks = new Set<() => void>()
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
        let told: boolean | undefined
        const look = () => {
          const isIntersecting = isInside(target, this.options)
          if (!looks.has(look) || isIntersecting === told) return
          told = isIntersecting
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
    observers: () => looks.size,
  }
}
