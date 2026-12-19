<script setup lang="ts">
/**
 * Barre du pourcentage trouvé d'une collection ou d'une de ses catégories, remplie en or sombre, en vert de succès à
 * 100 % (tout est trouvé : collectionPercent n'arrondit à 100 que dans ce cas).
 */
defineProps<{
  /** nom de ce qui est mesuré, pour le lecteur d'écran */
  label: string
  /** pourcentage trouvé, entier de 0 à 100 */
  percent: number
}>()
</script>

<template>
  <div
    class="collection-bar"
    :class="{ complete: percent === 100 }"
    role="progressbar"
    aria-valuemin="0"
    aria-valuemax="100"
    :aria-valuenow="percent"
    :aria-label="label"
  >
    <div class="fill" :style="{ width: `${percent}%` }" />
  </div>
</template>

<style scoped>
/* comme la barre d'expérience : fond des pastilles, remplie en or sombre ; complète en vert de succès */
.collection-bar {
  height: 6px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--panel-2);
  overflow: hidden;
}
.fill {
  height: 100%;
  background: var(--gold-dim);
}
.complete .fill {
  background: #9fd49a;
}
</style>
