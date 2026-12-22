<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import type { ItemPage } from '../api'
import { itemLang, LANGUAGES, t } from '../i18n'
import type { ItemFilterValues } from '../itemFilters'
import ItemTypeIcon from './ItemTypeIcon.vue'
import ViewSelector from './ViewSelector.vue'

/**
 * Search window of the Items tab: the text, its help and its examples, then the filters. The parent keeps the values:
 * each change is sent alone, with its new value.
 */
const props = defineProps<{
  filters: ItemFilterValues
  /** values offered by the last results; none before the first ones */
  facets: Pick<ItemPage, 'qualities' | 'categories' | 'codes' | 'owners'> | null
}>()
const emit = defineEmits<{ change: [change: Partial<ItemFilterValues>]; reset: [] }>()

/** a filter as the model of its field */
const field = <K extends keyof ItemFilterValues>(name: K) =>
  computed({
    get: () => props.filters[name],
    set: (value) => emit('change', { [name]: value }),
  })
const q = field('q')
const scope = field('scope')
const ethereal = field('ethereal')
const buffered = field('buffered')
const minSockets = field('minSockets')
const owner = field('owner')

const searchInput = ref<HTMLInputElement | null>(null)
onMounted(() => searchInput.value!.focus())

/** views of the location filter */
const scopes = computed(() =>
  (['all', 'active', 'archived'] as const).map((value) => ({ value, label: t(`items.${value}`) })),
)

function toggleFacet(kind: 'category' | 'quality' | 'code', key: string) {
  emit('change', { [kind]: props.filters[kind] === key ? '' : key })
}

/** categories that offer a filter by base type (size of the charms) */
const SUB_TYPE_CATEGORIES = new Set(['char'])

const EXAMPLES = computed(() => LANGUAGES[itemLang.value].searchExamples)
</script>

<template>
  <aside class="filters-window window">
    <h2 class="window-title">{{ t('items.searchLabel') }}</h2>
    <div class="filters scroll">
      <div class="search">
        <input
          ref="searchInput"
          v-model="q"
          type="search"
          :placeholder="t('items.search')"
          :aria-label="t('items.searchLabel')"
        />
        <div class="help faint" v-html="t('items.help')" />
        <div class="examples">
          <button v-for="ex in EXAMPLES" :key="ex" class="small" @click="q = ex">{{ ex }}</button>
        </div>
      </div>

      <div class="block">
        <div class="block-title">{{ t('items.location') }}</div>
        <ViewSelector v-model="scope" :label="t('items.location')" wide :options="scopes" />
      </div>

      <div v-if="facets" class="block">
        <div class="block-title">{{ t('items.quality') }}</div>
        <div class="chips">
          <button
            v-for="f in facets.qualities"
            :key="f.key"
            class="chip"
            :class="[{ on: filters.quality === f.key }, f.key === 'runeword' ? 'q-runeword' : 'q-' + f.key]"
            @click="toggleFacet('quality', f.key)"
          >
            {{ f.label }} <span class="n">{{ f.count }}</span>
          </button>
        </div>
      </div>

      <div v-if="facets" class="block">
        <div class="block-title">{{ t('items.type') }}</div>
        <div class="chips">
          <button
            v-for="f in facets.categories"
            :key="f.key"
            class="chip"
            :class="{ on: filters.category === f.key }"
            @click="toggleFacet('category', f.key)"
          >
            {{ f.label }} <span class="n">{{ f.count }}</span>
          </button>
        </div>
        <div v-if="SUB_TYPE_CATEGORIES.has(filters.category) && facets.codes?.length" class="chips sub-types">
          <button
            v-for="f in facets.codes"
            :key="f.key"
            class="chip"
            :class="{ on: filters.code === f.key }"
            @click="toggleFacet('code', f.key)"
          >
            <ItemTypeIcon
              :code="f.key.split(',')[0]"
              :category="filters.category"
              :category-label="f.label"
              quality="normal"
              small
            />
            {{ f.label }} <span class="n">{{ f.count }}</span>
          </button>
        </div>
      </div>

      <div class="block">
        <div class="block-title">{{ t('items.options') }}</div>
        <label class="opt"><input v-model="ethereal" type="checkbox" /> {{ t('items.etherealOnly') }}</label>
        <label class="opt"><input v-model="buffered" type="checkbox" /> {{ t('items.bufferedOnly') }}</label>
        <label class="opt">
          {{ t('items.minSockets') }}
          <select v-model="minSockets">
            <option value="">—</option>
            <option v-for="n in 6" :key="n" :value="n">{{ n }}</option>
          </select>
        </label>
        <label class="opt">
          {{ t('items.owner') }}
          <select v-model="owner" class="owner">
            <option value="">{{ t('items.all') }}</option>
            <option v-for="o in facets?.owners ?? []" :key="o.key" :value="o.key">{{ o.label }} ({{ o.count }})</option>
          </select>
        </label>
      </div>
      <button @click="emit('reset')">{{ t('items.reset') }}</button>
    </div>
  </aside>
</template>

<style scoped>
.filters {
  flex: 1;
  min-height: 0;
  padding: 14px 10px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.search input {
  width: 100%;
  padding: 9px 12px;
  font-size: 15px;
}
.help {
  font-size: 11.5px;
  margin-top: 6px;
}
.examples {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 6px;
}
.block-title {
  font-size: 11px;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: var(--faint);
  margin-bottom: 6px;
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}
.sub-types {
  margin-top: 6px;
  padding-left: 8px;
  border-left: 2px solid var(--border);
}
.sub-types .chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}
.chip {
  padding: 3px 9px;
  font-size: 12.5px;
  background: var(--panel-2);
  border-color: var(--border);
}
.chip.on {
  border-color: var(--gold);
  background: var(--chosen-bg);
}
.chip .n {
  color: var(--faint);
  font-size: 11px;
  margin-left: 2px;
}
.opt {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
  color: var(--muted);
}
.opt select {
  flex: 1;
}
.owner {
  max-width: 180px;
}
.small {
  font-size: 12px;
}
</style>
