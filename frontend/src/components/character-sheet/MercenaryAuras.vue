<script setup lang="ts">
import type { MercenaryAura } from '../../api'
import { formatNumber, t } from '../../i18n'
import { skillIcon } from '../../skillIcons'

/**
 * "Auras" panel of the Mercenary tab, in its side window, beside the card of the mercenary: the auras given by the
 * items it wears, one line per aura (icon of the skill, or its name alone without an image, then its name and its
 * level), and under it the items that give it, each one a link that emits `pick` with its identifier. Nothing without
 * an aura. The icon (the name without an image) is a button that chooses the aura, detailed under the panel: `select`
 * emits its identifier (`skill`), or null for the aura already chosen (its detail closes), like the skills of the
 * Skills tab.
 */
const props = defineProps<{ auras: MercenaryAura[]; selectedId?: string | null }>()
const emit = defineEmits<{ pick: [itemId: string]; select: [skill: string | null] }>()

const choose = (skill: string) => emit('select', skill === props.selectedId ? null : skill)
</script>

<template>
  <div v-if="auras.length" class="panel merc-auras">
    <h4 class="panel-title">{{ t('mercenary.auras') }}</h4>
    <div v-for="aura in auras" :key="aura.skill" class="aura" :class="{ selected: aura.skill === selectedId }">
      <div class="aura-head">
        <button
          type="button"
          class="pick"
          :aria-pressed="aura.skill === selectedId"
          @click="choose(aura.skill)"
        >
          <img
            v-if="skillIcon(aura.skill)"
            class="skill-icon"
            :src="skillIcon(aura.skill)"
            :alt="aura.name"
            :title="aura.name"
            draggable="false"
          />
          <span v-else class="aura-name">{{ aura.name }}</span>
        </button>
        <span v-if="skillIcon(aura.skill)" class="aura-name">{{ aura.name }}</span>{{ ' ' }}
        <span class="aura-level">{{ t('chars.level', { n: formatNumber(aura.level) }) }}</span>
      </div>
      <div class="aura-sources muted">
        <template v-for="(s, i) in aura.sources" :key="s.itemId!">
          {{ i ? ', ' : '' }}<button type="button" class="link" @click="emit('pick', s.itemId!)">{{ s.name }}</button>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.merc-auras {
  display: flex;
  flex-direction: column;
  gap: 8px;
  font-size: 13px;
}
.merc-auras .panel-title {
  margin-bottom: 0;
}
/* icon, name and level of the aura, centred on one line like the variant of the mercenary card */
.aura-head {
  display: flex;
  align-items: center;
  gap: 6px;
}
.aura-level {
  color: var(--blue);
}
/* items that give the aura: under its name, aligned with it (width of the icon and gap) */
.aura-sources {
  padding-left: 38px;
}
/* clickable icon (or name without an image): a button without frame nor background, like the icons of the Skills tab;
   hovered, its frame turns dim gold; chosen (detailed under the panel), gold frame and halo, name in gold */
.pick {
  display: flex;
  padding: 0;
  border: 0;
  background: none;
  color: inherit;
  font: inherit;
}
.pick:hover:not(:disabled) {
  background: none;
}
.pick:hover .skill-icon {
  border-color: var(--gold-dim);
}
.selected .skill-icon {
  border-color: var(--gold);
  box-shadow: 0 0 0 1px var(--gold);
}
.selected .aura-name {
  color: var(--gold);
}
/* icon of the skill: square (the one of the mercenary card) */
.skill-icon {
  width: 32px;
  height: 32px;
  border: 1px solid var(--border);
}
</style>
