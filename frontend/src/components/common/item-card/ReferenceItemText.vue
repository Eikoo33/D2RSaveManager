<script setup lang="ts">
import { computed } from 'vue'
import type { ReferenceItem, ReferenceSetBonus, ValueRange } from '../../../api'
import { tItem, tItemCount } from '../../../i18n'
import { qualityClass } from '../../../store'
import ItemPicture from './ItemPicture.vue'

/** Text of an item described from the game tables, whether the user owns it or not: the ranges in place of the values. */
const props = defineProps<{ item: ReferenceItem }>()

/** the catalogue of the reference items holds no runeword */
const quality = computed(() => qualityClass(props.item.quality, false, props.item.category))
const meta = computed(() => {
  const { qualityLabel, categoryLabel, tier } = props.item
  return [qualityLabel, categoryLabel, ...(tier ? [tItem(`tier.${tier}`)] : [])].join(' · ')
})
/** "108-123", with the hyphen of the ranges of the properties; a single number when the value is fixed */
const span = ({ min, max }: ValueRange) => (min === max ? `${min}` : `${min}-${max}`)
/** what set bonuses ask for; empty when neither the full set nor a number of pieces is given */
function condition({ pieces, full }: ReferenceSetBonus): string {
  if (full) return tItem('tip.fullSet')
  return pieces ? tItem('tip.pieces', { n: pieces }) : ''
}
/** the bonuses of the item itself, then those of its whole set: a block each, left out when it has none */
const bonusBlocks = computed(() =>
  [true, false]
    .map((own) => ({ own, bonuses: props.item.setBonuses.filter((bonus) => bonus.own === own) }))
    .filter(({ bonuses }) => bonuses.length),
)
</script>

<template>
  <div class="tooltip">
    <ItemPicture :item="item" :class="quality" />
    <div class="name" :class="quality">{{ item.name }}</div>
    <div class="base" :class="quality">{{ item.baseName }}</div>
    <div class="meta">{{ meta }}</div>
    <div v-if="item.defense" class="line">{{ tItem('tip.defense', { n: span(item.defense) }) }}</div>
    <div v-if="item.oneHandDamage" class="line">{{ tItem('tip.oneHandDamage', { ...item.oneHandDamage }) }}</div>
    <div v-if="item.twoHandDamage" class="line">{{ tItem('tip.twoHandDamage', { ...item.twoHandDamage }) }}</div>
    <div v-if="item.throwDamage" class="line">{{ tItem('tip.throwDamage', { ...item.throwDamage }) }}</div>
    <div v-if="item.maxDurability" class="line">
      {{ tItem('tip.durability', { n: item.maxDurability, max: item.maxDurability }) }}
    </div>
    <div v-if="item.requiredClass" class="line">{{ tItem('tip.classOnly', { name: item.requiredClass.name }) }}</div>
    <div v-if="item.dexterityReq" class="line">{{ tItem('tip.dexterityReq', { n: item.dexterityReq }) }}</div>
    <div v-if="item.strengthReq" class="line">{{ tItem('tip.strengthReq', { n: item.strengthReq }) }}</div>
    <div v-if="item.levelReq" class="line">{{ tItem('tip.levelReq', { n: item.levelReq }) }}</div>
    <div v-if="item.sockets" class="line">{{ tItem('tip.sockets', { n: span(item.sockets) }) }}</div>
    <div v-if="item.ethereal" class="line">{{ tItem('tip.ethereal') }}</div>
    <div v-if="item.properties.length" class="props">
      <div v-for="(p, i) in item.properties" :key="i" :class="{ variable: p.min !== undefined }">{{ p.text }}</div>
    </div>
    <div v-for="{ own, bonuses } in bonusBlocks" :key="`${own}`" class="set" :class="{ 'q-set-bonus': !own }">
      <div class="set-title">{{ tItem(own ? 'tip.setBonuses' : 'tip.wholeSetBonuses') }}</div>
      <template v-for="(bonus, i) in bonuses" :key="i">
        <div v-if="condition(bonus)" class="pieces">{{ condition(bonus) }}</div>
        <div v-for="(line, j) in bonus.lines" :key="j">{{ line }}</div>
      </template>
    </div>
    <div v-if="item.undescribed" class="undescribed">
      {{ tItemCount('tip.undescribed', item.undescribed, { n: item.undescribed }) }}
    </div>
  </div>
</template>

<style scoped src="./itemText.css"></style>
<style scoped>
/* value that the game picks in a range: the gold of the rolls, among the blue of the fixed ones */
.variable {
  color: var(--gold);
}
/* bonuses of the whole set: the gold of the game, over the green of the shared style */
.set.q-set-bonus {
  color: var(--q-set-bonus);
}
/* what the next bonuses ask for */
.pieces {
  margin-top: 3px;
  font-size: 12.5px;
  color: var(--muted);
}
.undescribed {
  margin-top: 8px;
  color: var(--muted);
}
</style>
