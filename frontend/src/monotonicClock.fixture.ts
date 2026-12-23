/**
 * A clock over `now` that never goes back. When `now` goes back, the clock moves one millisecond forward, then follows
 * `now` again from there. It does not stay still until `now` catches up: Vue also ignores an event as old as its
 * listener.
 */
export function monotonic(now: () => number): () => number {
  let last = -Infinity
  let offset = 0
  return () => {
    const time = now()
    if (time + offset < last) offset = last + 1 - time
    last = time + offset
    return last
  }
}
