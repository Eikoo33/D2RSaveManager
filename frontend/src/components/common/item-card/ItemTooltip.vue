<script setup lang="ts">
import type { DescribedItem } from '../../../api'
import { qualityClass } from '../../../store'
import { tItem } from '../../../i18n'
import { itemIcon } from '../../../itemIcons'
import { itemTypeIcon } from '../../../itemTypeIcons'

/**
 * character that would wear the item: its unmet requirements are in red. Without a class (mercenary), the class
 * requirement is never in red
 */
export interface Wearer {
  level: number
  strength: number
  dexterity: number
  classId?: number | null
}

/** `compact`: the picture, the name, the runes of a runeword, the base and the quality alone */
const props = defineProps<{ item: DescribedItem; wearer?: Wearer; compact?: boolean }>()

/** class of the line of a requirement: red (`unmet`) when the wearer does not meet it */
const req = (met: (w: Wearer) => boolean) => ({ unmet: props.wearer && !met(props.wearer) })
/** class requirement: never in red for a wearer without a class */
const classMet = (id: number) => (w: Wearer) => w.classId == null || w.classId === id

/** size of an inventory cell for the image of the item, above the name */
const CELL_PX = 28

/** real image (scaled to its size in the inventory) or pictogram of its category */
function picture(item: DescribedItem) {
  const icon = itemTypeIcon(item.code, item.category, item)
  const style =
    icon.kind === 'image'
      ? { width: `${(item.invWidth ?? 1) * CELL_PX}px`, height: `${(item.invHeight ?? 1) * CELL_PX}px` }
      : { width: `${CELL_PX * 1.5}px`, height: `${CELL_PX * 1.5}px` }
  return { icon, style }
}

/** runes socketed in a runeword, in the order of the sockets */
const runes = (item: DescribedItem) => (item.runeword ? item.socketed : [])

function meta(item: DescribedItem): string {
  const parts = [item.qualityLabel, item.categoryLabel]
  if (item.tier) parts.push(tItem(`tier.${item.tier}`))
  if (item.itemLevel > 1) parts.push(`iLvl ${item.itemLevel}`)
  return parts.join(' · ')
}
</script>

<template>
  <div class="tooltip">
    <div class="picture" :class="qualityClass(item.quality, item.runeword, item.category)" :style="picture(item).style" aria-hidden="true">
      <img v-if="picture(item).icon.kind === 'image'" :src="(picture(item).icon as { src: string }).src" alt="" />
      <svg v-else viewBox="0 0 24 24">
        <path v-for="(d, i) in (picture(item).icon as { paths: string[] }).paths" :key="i" :d="d" />
      </svg>
    </div>
    <div class="name" :class="qualityClass(item.quality, item.runeword, item.category)">{{ item.name }}</div>
    <div v-if="runes(item).length" class="runes">
      <span v-for="(s, i) in runes(item)" :key="i" class="rune" :title="s.name">
        <img v-if="itemIcon(s.code)" :src="itemIcon(s.code)" :alt="s.name" />
        <span v-else class="rune-text">{{ s.name }}</span>
      </span>
    </div>
    <div
      v-if="item.baseName !== item.name"
      class="base"
      :class="item.runeword || item.quality === 'normal' ? 'q-inferior' : qualityClass(item.quality, item.runeword, item.category)"
    >
      {{ item.baseName }}
    </div>
    <div class="meta">{{ meta(item) }}</div>
    <template v-if="!compact">
      <div v-if="item.defense !== null" class="line">{{ tItem('tip.defense', { n: item.defense }) }}</div>
      <div v-if="item.maxDurability" class="line">{{ tItem('tip.durability', { n: item.durability, max: item.maxDurability }) }}</div>
      <div v-if="item.quantity !== null" class="line">{{ tItem('tip.quantity', { n: item.quantity }) }}</div>
      <div v-if="item.requiredClass" class="line" :class="req(classMet(item.requiredClass.id))">
        {{ tItem('tip.classOnly', { name: item.requiredClass.name }) }}
      </div>
      <div v-if="item.dexterityReq" class="line" :class="req((w) => w.dexterity >= item.dexterityReq!)">
        {{ tItem('tip.dexterityReq', { n: item.dexterityReq }) }}
      </div>
      <div v-if="item.strengthReq" class="line" :class="req((w) => w.strength >= item.strengthReq!)">
        {{ tItem('tip.strengthReq', { n: item.strengthReq }) }}
      </div>
      <div v-if="item.levelReq" class="line" :class="req((w) => w.level >= item.levelReq!)">
        {{ tItem('tip.levelReq', { n: item.levelReq }) }}
      </div>
      <div v-if="!item.identified" class="line warn">{{ tItem('tip.unidentified') }}</div>

      <div v-if="item.properties.length" class="props">
        <div v-for="(p, i) in item.properties" :key="i">{{ p }}</div>
      </div>
      <div v-if="item.ethereal || item.sockets" class="props">
        <div v-if="item.ethereal && item.sockets">{{ tItem('tip.ethSocketed', { n: item.sockets }) }}</div>
        <div v-else-if="item.ethereal">{{ tItem('tip.ethereal') }}</div>
        <div v-else>{{ tItem('tip.socketed', { n: item.sockets }) }}</div>
      </div>
      <div v-if="item.setBonuses.length" class="set">
        <div class="set-title">{{ tItem('tip.setBonuses') }}</div>
        <div v-for="(p, i) in item.setBonuses" :key="i">{{ p }}</div>
      </div>
      <div v-if="item.socketed.length" class="sockets">
        <div class="set-title">{{ tItem('tip.socketedItems') }}</div>
        <div v-for="(s, i) in item.socketed" :key="i" class="socket">
          <span :class="qualityClass(s.quality, s.runeword, s.category)">{{ s.name }}</span>
          <span v-if="s.properties.length" class="faint"> — {{ s.properties.join(', ') }}</span>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
/* the frame is the one of its block (ItemCardColumn) */
.tooltip {
  padding: 10px 14px 12px;
  text-align: center;
  font-size: 13.5px;
  line-height: 1.42;
}
.picture {
  display: flex;
  align-items: center;
  justify-content: center;
  margin: 0 auto 4px;
}
.picture img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}
.picture svg {
  width: 100%;
  height: 100%;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.3;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.name {
  font-size: 17px;
  font-weight: 600;
}
.runes {
  display: flex;
  justify-content: center;
  gap: 3px;
  margin: 3px 0;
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
  font-size: 14.5px;
}
.meta {
  color: var(--muted);
  font-size: 12.5px;
  margin: 1px 0 6px;
}
.line {
  color: var(--text);
}
.warn {
  color: var(--red);
}
.line.unmet {
  color: var(--game-red);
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
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: var(--muted);
  margin-bottom: 2px;
}
.socket {
  font-size: 12.5px;
}
</style>
