/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { ref } from 'vue'
import { keepRefusal } from './refusal'

describe('refusal of an action, shown in its window', () => {
  it('keeps the message of a refused action, cleared as soon as the next one starts', async () => {
    const refusal = ref<string | null>(null)
    expect(await keepRefusal(refusal, () => Promise.reject(new Error('No.')))).toBe(false)
    expect(refusal.value).toBe('No.')
    const next = keepRefusal(refusal, () => Promise.resolve())
    expect(refusal.value).toBeNull()
    expect(await next).toBe(true)
    expect(refusal.value).toBeNull()
  })
})
