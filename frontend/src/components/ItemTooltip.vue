<script setup lang="ts">
import type { DescribedItem } from '../api'
import { qualityClass } from '../store'
import { t } from '../i18n'
import { itemIcon } from '../itemIcons'

defineProps<{ item: DescribedItem; compact?: boolean }>()

/** runes serties d'un mot runique, dans l'ordre des sockets */
const runes = (item: DescribedItem) => (item.runeword ? item.socketed : [])


function meta(item: DescribedItem): string {
  const parts = [item.qualityLabel, item.categoryLabel]
  if (item.tier) parts.push(t(`tier.${item.tier}`))
  if (item.itemLevel > 1) parts.push(`iLvl ${item.itemLevel}`)
  return parts.join(' · ')
}
</script>

<template>
  <div class="tooltip" :class="{ compact }">
    <div class="name" :class="qualityClass(item.quality, item.runeword)">{{ item.name }}</div>
    <div v-if="runes(item).length" class="runes">
      <span v-for="(s, i) in runes(item)" :key="i" class="rune" :title="s.name">
        <img v-if="itemIcon(s.code)" :src="itemIcon(s.code)" :alt="s.name" />
        <span v-else class="rune-text">{{ s.name }}</span>
      </span>
    </div>
    <div
      v-if="item.baseName !== item.name"
      class="base"
      :class="item.runeword || item.quality === 'normal' ? 'q-inferior' : qualityClass(item.quality, item.runeword)"
    >
      {{ item.baseName }}
    </div>
    <div class="meta">{{ meta(item) }}</div>
    <div v-if="item.defense !== null" class="line">{{ t('tip.defense', { n: item.defense }) }}</div>
    <div v-if="item.maxDurability" class="line">{{ t('tip.durability', { n: item.durability, max: item.maxDurability }) }}</div>
    <div v-if="item.quantity !== null" class="line">{{ t('tip.quantity', { n: item.quantity }) }}</div>
    <div v-if="item.levelReq" class="line">{{ t('tip.levelReq', { n: item.levelReq }) }}</div>
    <div v-if="!item.identified" class="line warn">{{ t('tip.unidentified') }}</div>

    <div v-if="item.properties.length" class="props">
      <div v-for="(p, i) in item.properties" :key="i">{{ p }}</div>
    </div>
    <div v-if="item.ethereal || item.sockets" class="props">
      <div v-if="item.ethereal && item.sockets">{{ t('tip.ethSocketed', { n: item.sockets }) }}</div>
      <div v-else-if="item.ethereal">{{ t('tip.ethereal') }}</div>
      <div v-else>{{ t('tip.socketed', { n: item.sockets }) }}</div>
    </div>
    <div v-if="item.setBonuses.length" class="set">
      <div class="set-title">{{ t('tip.setBonuses') }}</div>
      <div v-for="(p, i) in item.setBonuses" :key="i">{{ p }}</div>
    </div>
    <div v-if="item.socketed.length" class="sockets">
      <div class="set-title">{{ t('tip.socketedItems') }}</div>
      <div v-for="(s, i) in item.socketed" :key="i" class="socket">
        <span :class="qualityClass(s.quality, s.runeword)">{{ s.name }}</span>
        <span v-if="s.properties.length" class="faint"> — {{ s.properties.join(', ') }}</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.tooltip {
  background: rgba(8, 7, 6, 0.96);
  border: 1px solid var(--border-strong);
  border-radius: 8px;
  padding: 14px 16px;
  text-align: center;
  font-size: 13.5px;
  box-shadow: var(--shadow);
}
.tooltip.compact {
  box-shadow: none;
  padding: 10px 12px;
}
.name {
  font-family: Georgia, serif;
  font-size: 16px;
  font-weight: 600;
}
.runes {
  display: flex;
  justify-content: center;
  gap: 4px;
  margin: 4px 0 3px;
}
.rune img {
  width: 26px;
  height: 26px;
  display: block;
  image-rendering: auto;
}
.rune-text {
  font-size: 11.5px;
  color: var(--q-crafted, var(--gold));
}
.base {
  font-family: Georgia, serif;
  margin-top: 1px;
}
.meta {
  color: var(--faint);
  font-size: 12px;
  margin: 4px 0 6px;
}
.line {
  color: var(--text);
}
.warn {
  color: var(--red);
}
.props {
  color: var(--q-magic);
  margin-top: 6px;
}
.set {
  color: var(--q-set);
  margin-top: 8px;
}
.sockets {
  margin-top: 8px;
}
.set-title {
  font-size: 11px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--faint);
  margin-bottom: 2px;
}
.socket {
  font-size: 12.5px;
}
</style>
