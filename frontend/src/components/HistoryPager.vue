<script setup lang="ts">
import { computed } from 'vue'
import { formatNumber, t } from '../i18n'

// Pagination d'un historique (copies, scans) : page précédente / suivante et nombre de lignes par page.
const props = defineProps<{ total: number; page: number; size: number }>()
const emit = defineEmits<{ 'update:page': [page: number]; 'update:size': [size: number] }>()

/** tailles de page proposées */
const SIZES = [20, 50, 100]

const pages = computed(() => Math.max(1, Math.ceil(props.total / props.size)))
const from = computed(() => (props.total ? props.page * props.size + 1 : 0))
const to = computed(() => Math.min(props.total, (props.page + 1) * props.size))

function go(page: number) {
  emit('update:page', Math.max(0, Math.min(pages.value - 1, page)))
}

function setSize(e: Event) {
  emit('update:size', Number((e.target as HTMLSelectElement).value))
}
</script>

<template>
  <div class="pager">
    <span class="faint">{{
      t('pager.range', { from: formatNumber(from), to: formatNumber(to), total: formatNumber(total) })
    }}</span>
    <div class="nav">
      <button type="button" class="small" :disabled="page <= 0" :title="t('pager.first')" @click="go(0)">«</button>
      <button type="button" class="small" :disabled="page <= 0" :title="t('pager.prev')" @click="go(page - 1)">
        ‹
      </button>
      <span class="pos">{{ t('pager.page', { page: page + 1, pages }) }}</span>
      <button type="button" class="small" :disabled="page >= pages - 1" :title="t('pager.next')" @click="go(page + 1)">
        ›
      </button>
      <button type="button" class="small" :disabled="page >= pages - 1" :title="t('pager.last')" @click="go(pages - 1)">
        »
      </button>
    </div>
    <label class="size">
      <select :value="size" @change="setSize">
        <option v-for="s in SIZES" :key="s" :value="s">{{ s }}</option>
      </select>
      <span class="faint">{{ t('pager.perPage') }}</span>
    </label>
  </div>
</template>

<style scoped>
.pager {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 8px 2px 0;
  font-size: 12.5px;
}
.nav {
  display: flex;
  align-items: center;
  gap: 4px;
  margin-left: auto;
}
.pos {
  min-width: 90px;
  text-align: center;
  font-variant-numeric: tabular-nums;
}
.size {
  display: flex;
  align-items: center;
  gap: 6px;
}
.size select {
  padding: 3px 6px;
}
</style>
