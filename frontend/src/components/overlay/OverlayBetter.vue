<script setup lang="ts">
import { emptyText, foundItems } from '../../foundItems'
import { t } from '../../i18n'
import { withOther } from '../../overlayViews'
import { shownBetter } from '../../spareCopies'
import GrowingRows from '../common/item-list/GrowingRows.vue'
import SpareValues from '../common/item-list/SpareValues.vue'
import OverlayListRow from './OverlayListRow.vue'
import OverlaySpareList from './OverlaySpareList.vue'

/** Part "Upgrades" of the view Mules: the stored copies better than a worn one, compared with it. */
</script>

<template>
  <OverlaySpareList v-slot="{ lists }" :help="t('overlay.betterHelp')">
    <!-- the rows of another text start from their top -->
    <ul v-if="shownBetter.length" :key="foundItems.text" class="rows better-rows">
      <GrowingRows v-slot="{ shown }" :rows="shownBetter">
        <OverlayListRow
          v-for="{ worn, stored } in shown"
          :key="`${worn.id} ${stored.id}`"
          :item="stored.item"
          :copies="[stored]"
          :compared-with="withOther('worn', worn.id)"
        >
          <SpareValues class="why" :copy="stored" :other="worn" against="worn" plain />
        </OverlayListRow>
      </GrowingRows>
    </ul>
    <p v-else class="empty">{{ emptyText(lists.better, 'spare.noBetter') }}</p>
  </OverlaySpareList>
</template>

<style scoped src="./overlayListPart.css"></style>
