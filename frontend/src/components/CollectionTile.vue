<script setup lang="ts">
import { computed } from 'vue'
import type { CollectionEntry } from '../api'
import { entryTone, nameFit } from '../collectionWall'
import { t } from '../i18n'
import { itemTypeIcon } from '../itemTypeIcons'

/**
 * Tuile d'une entrée du mur de la collection : son image (un mot runique : ses runes côte à côte, dans l'ordre), son
 * nom dessous, dans la couleur de sa qualité, un peu plus petit quand un de ses mots sortirait de la tuile.
 * - manquante : grisée, simple image (rien à ouvrir) ;
 * - trouvée : un bouton qui émet `open` avec lui-même (le mur y rend le focus) ; plus possédée, une marque discrète ;
 * - nouveauté (`find.novelty`) : bordure dorée et « Nouveau ».
 * `shown` : son détail est ouvert (contour bleu de l'objet affiché).
 */
const props = defineProps<{ entry: CollectionEntry; shown?: boolean }>()
const emit = defineEmits<{ open: [tile: HTMLElement] }>()


const found = computed(() => props.entry.state !== 'missing')
const novelty = computed(() => props.entry.find?.novelty === true)
const label = computed(() =>
  t(novelty.value ? 'collection.wall.tileNew' : 'collection.wall.tile', {
    name: props.entry.name,
    state: t(`collection.wall.state.${props.entry.state}`),
  }),
)

const runeword = computed(() => props.entry.runes.length > 0)
/** taille du nom : réduite quand un mot sortirait de la tuile ; un mot runique élargit sa tuile et la garde */
const fit = computed(() => (runeword.value ? '' : nameFit(props.entry.name)))

/** images de la tuile : les runes d'un mot runique, sinon l'image (ou le pictogramme) de l'entrée */
const pictures = computed(() =>
  runeword.value
    ? props.entry.runes.map((code) => itemTypeIcon(code, 'rune'))
    : [itemTypeIcon(props.entry.code!, props.entry.category!, props.entry)],
)
</script>

<template>
  <component
    :is="found ? 'button' : 'div'"
    class="tile"
    :class="[entry.state, { runeword, novelty, shown }]"
    :type="found ? 'button' : undefined"
    :role="found ? undefined : 'img'"
    :title="label"
    :aria-label="label"
    @click="found && emit('open', $event.currentTarget as HTMLElement)"
  >
    <span class="pic" aria-hidden="true">
      <template v-for="(p, i) in pictures" :key="i">
        <img v-if="p.kind === 'image'" :src="p.src" alt="" />
        <svg v-else class="pic-svg" viewBox="0 0 24 24">
          <path v-for="(d, j) in p.paths" :key="j" :d="d" />
        </svg>
      </template>
    </span>
    <span class="name" :class="[entryTone(entry.key), fit]">{{ entry.name }}</span>
    <span v-if="novelty" class="new" aria-hidden="true">{{ t('collection.wall.new') }}</span>
    <svg v-if="entry.state === 'notOwned'" class="gone" viewBox="0 0 12 12" aria-hidden="true">
      <circle cx="6" cy="6" r="4.5" />
      <path d="M2.8 9.2 9.2 2.8" />
    </svg>
  </component>
</template>

<style scoped>
/* tuile compacte : image de 44 px, nom sur deux lignes au plus ; un mot runique s'élargit pour ses runes */
.tile {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  width: 86px;
  min-height: 86px;
  padding: 6px 4px 5px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: rgba(8, 7, 6, 0.55);
  color: var(--text);
  font: inherit;
  text-align: center;
}
.tile.runeword {
  width: auto;
  min-width: 86px;
}
button.tile:hover {
  background: var(--panel-2);
  border-color: var(--gold-dim);
}
.pic {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 1px;
  height: 44px;
}
.pic img {
  max-width: 64px;
  max-height: 44px;
  object-fit: contain;
}
.runeword .pic img {
  width: 24px;
  height: 24px;
}
.pic-svg {
  width: 28px;
  height: 28px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.name {
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  line-clamp: 2;
  overflow: hidden;
  font-family: Georgia, serif;
  font-size: 11.5px;
  font-weight: 600;
  line-height: 1.2;
}
/* nom dont un mot sortirait de la tuile (nameFit) : un, deux ou trois crans plus petit */
.name.smaller {
  font-size: 10.5px;
}
.name.smallest {
  font-size: 10px;
}
.name.tightest {
  font-size: 9.5px;
}
/* manquante : image grise et effacée, nom en texte secondaire (contraste 6,7:1 sur le fond de la tuile) */
.missing .pic {
  filter: grayscale(1);
  opacity: 0.4;
}
.missing .name {
  color: var(--muted);
  font-weight: normal;
}
/* plus possédée : bordure en tirets et petit cercle barré dans le coin haut droit */
.notOwned {
  border-style: dashed;
  border-color: var(--border-strong);
}
.gone {
  position: absolute;
  top: 3px;
  right: 3px;
  width: 12px;
  height: 12px;
  fill: none;
  stroke: var(--muted);
  stroke-width: 1.3;
}
/* nouveauté : bordure dorée et pastille « Nouveau », comme la pastille des nouveautés de l'onglet */
.tile.novelty {
  border-color: var(--gold);
}
.new {
  position: absolute;
  top: -7px;
  left: 50%;
  transform: translateX(-50%);
  padding: 0 5px;
  border: 1px solid var(--gold-dim);
  border-radius: 999px;
  background: var(--panel-2);
  color: var(--gold);
  font-size: 9.5px;
  line-height: 13px;
  white-space: nowrap;
}
/* détail ouvert : contour bleu de l'objet affiché */
.tile.shown {
  outline: 2px solid var(--selected);
  outline-offset: -1px;
  background: rgba(24, 40, 78, 0.9);
}
</style>
