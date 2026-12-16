<script setup lang="ts">
import type { MercenaryAura } from '../api'
import { formatNumber, t } from '../i18n'
import { skillIcon } from '../skillIcons'

/**
 * Panneau « Auras » de l'onglet Mercenaire, sous sa poupée et ses statistiques : les auras que donnent ses objets
 * portés, une ligne par aura (icône de la compétence, ou son nom seul sans image, puis son nom et son niveau), et
 * dessous les objets qui la donnent, chacun un lien qui émet `pick` avec son identifiant. Rien sans aura. L'icône (le
 * nom sans image) est un bouton qui choisit l'aura, détaillée dans la colonne de droite : `select` émet son identifiant
 * (`skill`), ou nul pour l'aura déjà choisie (retour à la colonne habituelle), comme les compétences de l'onglet
 * Compétences.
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
/* icône, nom et niveau de l'aura, alignés au centre comme la variante de la carte du mercenaire */
.aura-head {
  display: flex;
  align-items: center;
  gap: 6px;
}
.aura-level {
  color: var(--blue);
}
/* objets qui donnent l'aura : sous son nom, alignés sur lui (largeur de l'icône et écart) */
.aura-sources {
  padding-left: 38px;
}
/* icône (ou nom sans image) cliquable : un bouton sans cadre ni fond, comme les icônes de l'onglet Compétences ;
   survolée, son cadre passe à l'or terni ; choisie (détaillée à droite), cadre d'or et halo, nom en or */
.pick {
  display: flex;
  padding: 0;
  border: 0;
  border-radius: 4px;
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
/* icône de la compétence : carrée, coins arrondis comme dans le jeu (celle de la carte du mercenaire) */
.skill-icon {
  width: 32px;
  height: 32px;
  border: 1px solid var(--border);
  border-radius: 4px;
}
</style>
