/**
 * Step of the size of a character name on its card and on its row, by its length: the longest names of the game (15
 * characters) keep one line. The sizes are in `.character-name` of style.css, and in the variables of the two components.
 */
export function nameSize(name: string): 'long' | 'longest' | undefined {
  if (name.length >= 14) return 'longest'
  if (name.length >= 12) return 'long'
}
