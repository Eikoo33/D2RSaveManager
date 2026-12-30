<script setup lang="ts">
import type { DescribedItem } from '../../../api'
import type { ComparedLines } from '../../../cardPair'
import { qualityClass } from '../../../store'
import { tItem } from '../../../i18n'
import { itemIcon } from '../../../itemIcons'
import ComparedLine from './ComparedLine.vue'
import ItemPicture from './ItemPicture.vue'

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

/**
 * `compact`: the picture, the name, the runes of a runeword, the base and the quality alone.
 * `compared`: what differs from the card beside it. The text then takes the rows of the grid of both cards
 * (`ComparedCards`), each part in the row of its name.
 */
const props = defineProps<{ item: DescribedItem; wearer?: Wearer; compact?: boolean; compared?: ComparedLines }>()

/** row of a part in the grid of two cards; nothing for a card alone */
const row = (part: string) => props.compared && { gridRow: props.compared.rows[part] ?? part }
const gap = (part: string) => props.compared?.gaps[part]

/** class of the line of a requirement: red (`unmet`) when the wearer does not meet it */
const req = (met: (w: Wearer) => boolean) => ({ unmet: props.wearer && !met(props.wearer) })
/** class requirement: never in red for a wearer without a class */
const classMet = (id: number) => (w: Wearer) => w.classId == null || w.classId === id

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
  <div class="tooltip" :class="{ aligned: compared }">
    <ItemPicture
      :item="item"
      :class="qualityClass(item.quality, item.runeword, item.category)"
      :style="row('picture')"
    />
    <div class="name" :class="qualityClass(item.quality, item.runeword, item.category)" :style="row('name')"
      >{{ item.name }}</div
    >
    <div v-if="runes(item).length" class="runes" :style="row('runes')">
      <span v-for="(s, i) in runes(item)" :key="i" class="rune" :title="s.name">
        <img v-if="itemIcon(s.code)" :src="itemIcon(s.code)" :alt="s.name" />
        <span v-else class="rune-text">{{ s.name }}</span>
      </span>
    </div>
    <div
      v-if="item.baseName !== item.name"
      class="base"
      :class="item.runeword || item.quality === 'normal' ? 'q-inferior' : qualityClass(item.quality, item.runeword, item.category)"
      :style="row('base')"
    >
      {{ item.baseName }}
    </div>
    <div class="meta" :style="row('meta')">{{ meta(item) }}</div>
    <template v-if="!compact">
      <div v-if="item.defense !== null" class="line" :style="row('defense')">
        <ComparedLine :text="tItem('tip.defense', { n: item.defense })" :gap="gap('defense')" />
      </div>
      <div v-if="item.maxDurability" class="line" :style="row('durability')"
        >{{ tItem('tip.durability', { n: item.durability, max: item.maxDurability }) }}</div
      >
      <div v-if="item.quantity !== null" class="line" :style="row('quantity')"
        >{{ tItem('tip.quantity', { n: item.quantity }) }}</div
      >
      <div v-if="item.requiredClass" class="line" :class="req(classMet(item.requiredClass.id))" :style="row('class')">
        {{ tItem('tip.classOnly', { name: item.requiredClass.name }) }}
      </div>
      <div
        v-if="item.dexterityReq"
        class="line"
        :class="req((w) => w.dexterity >= item.dexterityReq!)"
        :style="row('dexterity')"
      >
        {{ tItem('tip.dexterityReq', { n: item.dexterityReq }) }}
      </div>
      <div
        v-if="item.strengthReq"
        class="line"
        :class="req((w) => w.strength >= item.strengthReq!)"
        :style="row('strength')"
      >
        {{ tItem('tip.strengthReq', { n: item.strengthReq }) }}
      </div>
      <div v-if="item.levelReq" class="line" :class="req((w) => w.level >= item.levelReq!)" :style="row('level')">
        {{ tItem('tip.levelReq', { n: item.levelReq }) }}
      </div>
      <div v-if="!item.identified" class="line warn" :style="row('unidentified')">{{ tItem('tip.unidentified') }}</div>

      <div v-if="item.properties.length" class="props">
        <div v-for="(p, i) in item.properties" :key="i" :style="row(`properties-${i}`)">
          <ComparedLine :text="p" :gap="gap(`properties-${i}`)" />
        </div>
      </div>
      <div v-if="item.ethereal || item.sockets" class="props">
        <div v-if="item.ethereal && item.sockets" :style="row('sockets')"
          >{{ tItem('tip.ethSocketed', { n: item.sockets }) }}</div
        >
        <div v-else-if="item.ethereal" :style="row('sockets')">{{ tItem('tip.ethereal') }}</div>
        <div v-else :style="row('sockets')">{{ tItem('tip.socketed', { n: item.sockets }) }}</div>
      </div>
      <div v-if="item.setBonuses.length" class="set">
        <div class="set-title" :style="row('set')">{{ tItem('tip.setBonuses') }}</div>
        <div v-for="(p, i) in item.setBonuses" :key="i" :style="row(`setBonuses-${i}`)">
          <ComparedLine :text="p" :gap="gap(`setBonuses-${i}`)" />
        </div>
      </div>
      <div v-if="item.socketed.length" class="sockets">
        <div class="set-title" :style="row('socketed')">{{ tItem('tip.socketedItems') }}</div>
        <div v-for="(s, i) in item.socketed" :key="i" class="socket" :style="row(`socketed-${i}`)">
          <span :class="qualityClass(s.quality, s.runeword, s.category)">{{ s.name }}</span>
          <span v-if="s.properties.length" class="faint"> — {{ s.properties.join(', ') }}</span>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped src="./itemText.css"></style>
<style scoped>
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
.warn {
  color: var(--red);
}
.line.unmet {
  color: var(--game-red);
}
.sockets {
  margin-top: 8px;
}
.socket {
  font-size: 12.5px;
}
/* beside another card: the rows are the ones of the grid of both. The gaps between the parts are rows too */
.aligned {
  display: grid;
  grid-template: subgrid / subgrid;
}
.aligned :is(.props, .set, .sockets) {
  display: contents;
}
</style>
