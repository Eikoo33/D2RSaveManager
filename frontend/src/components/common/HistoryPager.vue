<script setup lang="ts">
import { computed } from 'vue'
import { formatNumber, t } from '../../i18n'
import { PAGE_SIZES } from '../../pagedHistory'

// Pager of a history (backups, scans), in the foot of its window: previous / next page and number of rows per page.
const props = defineProps<{ total: number; page: number; size: number }>()
const emit = defineEmits<{ 'update:page': [page: number]; 'update:size': [size: number] }>()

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
  <div class="pager window-foot">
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
        <option v-for="s in PAGE_SIZES" :key="s" :value="s">{{ s }}</option>
      </select>
      <span class="faint">{{ t('pager.perPage') }}</span>
    </label>
  </div>
</template>

<style scoped>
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
