<script setup lang="ts">
import goldImage from '../../../assets/gold.png'
import { formatNumber, t } from '../../../i18n'

/**
 * Gold of a character or of a shared stash, on one line: the picture of the gold (the gold button of the game), where
 * the gold is, then the amount.
 */
defineProps<{
  /** where the gold is: on the character, in its personal stash, or in the shared stash */
  place: 'character' | 'personalStash' | 'stash'
  amount: number
}>()
</script>

<template>
  <span class="gold-line">
    <img :src="goldImage" :alt="t('gold.picture')" draggable="false" />
    <span>{{ t(`gold.${place}`) }}</span
    >{{ ' ' }}<b>{{ formatNumber(amount) }}</b>
  </span>
</template>

<style scoped>
.gold-line {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 1px 8px;
  border: 1px solid var(--border);
  background: var(--panel-2);
  font-size: 13px;
  color: var(--muted);
  white-space: nowrap;
}
/* the picture takes the padding of the line on its left and keeps the height of the text */
img {
  width: 20px;
  height: 20px;
  margin: -1px 0 -1px -4px;
  object-fit: contain;
}
b {
  font-weight: 600;
  color: var(--gold-pale);
}
</style>
