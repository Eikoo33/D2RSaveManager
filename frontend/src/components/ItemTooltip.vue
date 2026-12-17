<script setup lang="ts">
import { computed } from 'vue'
import type { DescribedItem } from '../api'
import { qualityClass } from '../store'
import { tItem } from '../i18n'
import { itemIcon } from '../itemIcons'
import { itemTypeIcon } from '../itemTypeIcons'
import { listsOf } from '../favourites'

/**
 * personnage qui porterait l'objet : ses exigences non remplies sont en rouge. Sans classe (mercenaire), l'exigence
 * de classe n'est jamais en rouge
 */
export interface Wearer {
  level: number
  strength: number
  dexterity: number
  classId?: number | null
}

/**
 * `itemId` : `ItemRecord.id` de l'objet lu, quand la vue en a un ; la fiche nomme alors les listes de favoris où il
 * est (la vue suit les favoris, `followFavourites()`)
 */
const props = defineProps<{ item: DescribedItem; wearer?: Wearer; itemId?: string }>()

/** listes de favoris où est l'objet : aucune sans id */
const inLists = computed(() => (props.itemId ? listsOf(props.itemId) : []))

/** classe de la ligne d'une exigence : rouge (`unmet`) quand le porteur ne la remplit pas */
const req = (met: (w: Wearer) => boolean) => ({ unmet: props.wearer && !met(props.wearer) })
/** exigence de classe : jamais en rouge pour un porteur sans classe */
const classMet = (id: number) => (w: Wearer) => w.classId == null || w.classId === id

/** taille d'une case de l'inventaire pour l'image de l'objet, au-dessus du nom */
const CELL_PX = 28

/** image réelle (à l'échelle de sa taille dans l'inventaire) ou pictogramme de sa catégorie */
function picture(item: DescribedItem) {
  const icon = itemTypeIcon(item.code, item.category, item)
  const style =
    icon.kind === 'image'
      ? { width: `${(item.invWidth ?? 1) * CELL_PX}px`, height: `${(item.invHeight ?? 1) * CELL_PX}px` }
      : { width: `${CELL_PX * 1.5}px`, height: `${CELL_PX * 1.5}px` }
  return { icon, style }
}

/** runes serties d'un mot runique, dans l'ordre des sockets */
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
    <div class="picture" :class="qualityClass(item.quality, item.runeword)" :style="picture(item).style" aria-hidden="true">
      <img v-if="picture(item).icon.kind === 'image'" :src="(picture(item).icon as { src: string }).src" alt="" />
      <svg v-else viewBox="0 0 24 24">
        <path v-for="(d, i) in (picture(item).icon as { paths: string[] }).paths" :key="i" :d="d" />
      </svg>
    </div>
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
        <span :class="qualityClass(s.quality, s.runeword)">{{ s.name }}</span>
        <span v-if="s.properties.length" class="faint"> — {{ s.properties.join(', ') }}</span>
      </div>
    </div>
    <div v-if="inLists.length" class="favourite-lists">
      <span class="star" aria-hidden="true">★</span>{{ ' ' }}{{ tItem('favourite.in', { lists: inLists.join(', ') }) }}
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
.picture {
  display: flex;
  align-items: center;
  justify-content: center;
  margin: 0 auto 8px;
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
.warn,
.line.unmet {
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
/* ligne des favoris, en dernier : elle dit où l'utilisateur a rangé l'objet, pas ce qu'il est dans le jeu */
.favourite-lists {
  color: var(--muted);
  font-size: 12.5px;
  margin-top: 8px;
}
.favourite-lists .star {
  color: var(--gold);
}
</style>
