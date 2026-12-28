<script setup lang="ts">
import { t } from '../../i18n'
import SpareValues from '../common/item-list/SpareValues.vue'
import OverlayListRow from './OverlayListRow.vue'
import OverlaySpareList from './OverlaySpareList.vue'

/** Part "Better than worn" of the view Mules: the stored copies better than a worn one, compared with it. */
</script>

<template>
  <OverlaySpareList v-slot="{ lists }" :help="t('overlay.betterHelp')">
    <ul v-if="lists.better.length" class="rows better-rows">
      <OverlayListRow
        v-for="{ worn, stored } in lists.better"
        :key="`${worn.id} ${stored.id}`"
        :item="stored.item"
        :copies="[stored]"
      >
        <SpareValues class="why" :copy="stored" :other="worn" against="worn" plain />
      </OverlayListRow>
    </ul>
    <p v-else class="empty">{{ t('spare.noBetter') }}</p>
  </OverlaySpareList>
</template>

<style scoped src="./overlayListPart.css"></style>
