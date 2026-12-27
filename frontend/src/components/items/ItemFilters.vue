<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import type { Facet, ItemPage } from '../../api'
import { itemLang, LANGUAGES, t } from '../../i18n'
import {
  type ItemFilterValues,
  sameValue,
  SUB_TYPE_CATEGORY,
  useReferenceValues,
  withReference,
} from '../../itemFilters'
import ExportMenu from './ExportMenu.vue'
import ItemTypeIcon from '../common/item-list/ItemTypeIcon.vue'
import ViewSelector from '../common/ViewSelector.vue'

/**
 * Search window of the Items tab: the text, then its help, its examples and the filters, which scroll alone, then the
 * export. The parent keeps the values: each change is sent alone, with its new value.
 */
const props = defineProps<{
  filters: ItemFilterValues
  /** values offered by the last results; none before the first ones */
  facets: Pick<ItemPage, 'qualities' | 'categories' | 'codes' | 'owners'> | null
  /** name of the chosen owner, which the last results may not offer */
  ownerName?: string
}>()
const emit = defineEmits<{ change: [change: Partial<ItemFilterValues>] }>()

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
/** the chosen owner stays in the list, without a number, when the results do not offer it */
const missingOwner = computed(() => owner.value && !props.facets?.owners.some((o) => o.key === owner.value))

const searchInput = ref<HTMLInputElement | null>(null)
onMounted(() => searchInput.value!.focus())
/** the cross disappears with the text: the cursor goes back to the field */
function clearSearch() {
  q.value = ''
  searchInput.value!.focus()
}

/** views of the filter of the saves */
const scopes = computed(() =>
  (['all', 'active', 'archived'] as const).map((value) => ({ value, label: t(`items.${value}`) })),
)

function toggleFacet(kind: 'category' | 'quality' | 'code', key: string) {
  emit('change', { [kind]: sameValue(props.filters[kind], key) ? '' : key })
}

const reference = useReferenceValues()
/** the filters by chips, once the first results are there: a value that the search does not find stays, at 0 */
const values = computed(() => {
  if (!props.facets) return null
  const { qualities, categories, codes = [] } = props.facets
  // an answer that holds charms but no size was read before the category was chosen: the next one gives the sizes
  const sizesToCome = !codes.length && categories.some((c) => c.key === SUB_TYPE_CATEGORY)
  const sized = props.filters.category === SUB_TYPE_CATEGORY && !sizesToCome
  return {
    quality: withReference(reference.value.qualities, qualities),
    category: withReference(reference.value.categories, categories),
    code: sized ? withReference(reference.value.codes, codes) : [],
  }
})
/** a chosen value stays clickable at 0, so that it can be removed */
function chipState(kind: 'category' | 'quality' | 'code', { key, count }: Facet) {
  const on = sameValue(props.filters[kind], key)
  return { class: ['chip', { on, zero: !count }], disabled: !count && !on }
}

const EXAMPLES = computed(() => LANGUAGES[itemLang.value].searchExamples)
</script>

<template>
  <aside class="filters-window window side">
    <h2 class="window-title">{{ t('items.searchLabel') }}</h2>
    <div class="search-field">
      <input
        ref="searchInput"
        v-model="q"
        type="search"
        :placeholder="t('items.search')"
        :aria-label="t('items.searchLabel')"
      />
      <button
        v-if="q"
        class="ghost"
        :title="t('items.clearSearch')"
        :aria-label="t('items.clearSearch')"
        @click="clearSearch"
      >
        ✕
      </button>
    </div>
    <div class="filters scroll">
      <div>
        <div class="help" v-html="t('items.help')" />
        <div class="examples">
          <button v-for="ex in EXAMPLES" :key="ex" class="small" @click="q = ex">{{ ex }}</button>
        </div>
      </div>

      <div class="block">
        <div class="block-title">{{ t('items.location') }}</div>
        <ViewSelector v-model="scope" :label="t('items.location')" wide :options="scopes" />
      </div>

      <div v-if="values" class="block">
        <div class="block-title">{{ t('items.quality') }}</div>
        <div class="chips">
          <button
            v-for="f in values.quality"
            :key="f.key"
            v-bind="chipState('quality', f)"
            :class="f.count ? 'q-' + f.key : ''"
            @click="toggleFacet('quality', f.key)"
          >
            {{ f.label }} <span class="n">{{ f.count }}</span>
          </button>
        </div>
      </div>

      <div v-if="values" class="block">
        <div class="block-title">{{ t('items.type') }}</div>
        <div class="chips">
          <button
            v-for="f in values.category"
            :key="f.key"
            v-bind="chipState('category', f)"
            @click="toggleFacet('category', f.key)"
          >
            {{ f.label }} <span class="n">{{ f.count }}</span>
          </button>
        </div>
        <div v-if="values.code.length" class="chips sub-types">
          <button
            v-for="f in values.code"
            :key="f.key"
            v-bind="chipState('code', f)"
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
        <div class="pair">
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
              <option v-if="missingOwner" :value="owner">{{ ownerName }}</option>
              <option v-for="o in facets?.owners ?? []" :key="o.key" :value="o.key">
                {{ o.label }} ({{ o.count }})
              </option>
            </select>
          </label>
        </div>
      </div>
    </div>

    <div class="export-foot">
      <ExportMenu />
      <p>{{ t('items.exportHint') }}</p>
    </div>
  </aside>
</template>

<style scoped>
.filters {
  flex: 1;
  min-height: 0;
  padding: 6px 10px 14px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.search-field {
  position: relative;
  flex: none;
  margin: 14px 10px 0;
}
.search-field input {
  width: 100%;
  padding: 9px 34px 9px 12px;
  font-size: 15px;
}
/* the browser draws its own cross, without a name nor the style of the application */
.search-field input::-webkit-search-cancel-button {
  display: none;
}
.search-field button {
  position: absolute;
  top: 50%;
  right: 3px;
  transform: translateY(-50%);
}
.help {
  font-size: 12.5px;
  line-height: 1.5;
  color: var(--muted);
}
/* the text comes from v-html, so :deep reaches it; a line never breaks inside a rule */
.help :deep(span) {
  white-space: nowrap;
}
.help :deep(kbd) {
  font: 12px/1 var(--body);
  padding: 1px 4px;
  border: 1px solid var(--border);
  background: var(--bg);
  color: var(--text);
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
  box-shadow: inset 0 0 0 1px var(--gold);
}
/* a value without item stays in its place, dimmed (the disabled button is dimmed further) */
.chip.zero {
  color: var(--faint);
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
.pair {
  display: grid;
  grid-template-columns: 84px minmax(0, 1fr);
  gap: 6px;
  align-items: end;
}
.pair .opt {
  display: grid;
  gap: 4px;
  font-size: 12px;
  margin-bottom: 0;
}
.pair select {
  width: 100%;
  font-size: 14px;
}
.small {
  font-size: 12px;
}
/* foot of the window, under the filters that scroll */
.export-foot {
  flex: none;
  display: grid;
  gap: 4px;
  margin: 0 10px;
  padding: 8px 0 10px;
  border-top: 1px solid var(--border);
}
.export-foot p {
  margin: 0;
  font-size: 12.5px;
  color: var(--muted);
}
</style>
