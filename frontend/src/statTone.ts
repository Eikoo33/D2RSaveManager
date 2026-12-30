/** Colours of the values of a wearer, by their classes: the tables of the statistics and the summary of the Overview */

/** colour of a value, against the one that it starts from */
export const change = (value: number, from: number) => ({ raised: value > from, lowered: value < from })

/** resistance at its maximum, `max` (the values received are already capped) */
export const capped = (value: number, max: number) => ({ capped: value >= max })
