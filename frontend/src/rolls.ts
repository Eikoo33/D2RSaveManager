import type { DescribedItem, RolledValue } from './api'

/** a roll of an item, as a line of its card shows it */
export interface RollLine extends Pick<RolledValue, 'value' | 'min' | 'max'> {
  /** nothing for the number of sockets, which the interface names itself */
  text: string | undefined
  /** place of the value in its range, from 0 (lowest) to 1 (best); null when it is out of its range or missing */
  position: number | null
}

/** text of the line of the card that shows the value; its own text without such a line, nothing for the sockets */
export const textOf = (item: DescribedItem, { place, line, text }: RolledValue) =>
  place === 'sockets' || line === undefined ? text : item[place][line]

/** rolls of an item, in the order of the backend. The item has some: its card shows nothing of them otherwise */
export const rollLines = (item: DescribedItem): RollLine[] =>
  item.rolls!.map((roll) => {
    const { value, min, max, inRange } = roll
    return { text: textOf(item, roll), value, min, max, position: inRange ? (value! - min) / (max - min) : null }
  })
