/**
 * Order of the answers that give one same value of the backend: the readings, and the changes that return it whole. A
 * reading answered after a later one, or after a change made meanwhile, no longer tells anything (`isLate`).
 */
export function createAnswerOrder() {
  let last = 0
  let shown = 0
  return {
    /** number of a reading that starts */
    ask: () => ++last,
    /** a reading that started later, or a change made since, is already shown */
    isLate: (reading: number) => reading < shown,
    /** the answer of this reading is shown; without a number, the one of a change: every reading in progress is late */
    show(reading = ++last) {
      shown = reading
    },
  }
}
