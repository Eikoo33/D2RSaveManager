<script setup lang="ts">
import { computed, useId } from 'vue'
import { store } from '../../store'
import { t } from '../../i18n'
import { REPOSITORY, USER_GUIDE } from '../../links'
import { newerRelease, versionState } from '../../updateCheck'
import ExternalIcon from '../common/ExternalIcon.vue'
import PopWindow from '../common/PopWindow.vue'

const emit = defineEmits<{ close: [] }>()

const RELEASES = `${REPOSITORY}/releases`

/** drawing of each state of the version, in its circle: a tick, an arrow down, a dash */
const MARKS = { latest: 'M7.5 12.5l3 3 6-7', newer: 'M12 7v9M8 12.5l4 4 4-4', unchecked: 'M8 12h8' }

/** second line of the state, around its link to the releases; none when the version is the latest */
const hint = computed(() => {
  if (versionState.value === 'latest') return null
  const key = versionState.value === 'newer' ? 'about.newerHint' : 'about.uncheckedHint'
  const [before, after] = t(key).split('{releases}')
  return { before, after }
})

/** opens another site, in a new tab */
const external = (href: string) => ({ href, target: '_blank', rel: 'noopener' })

/** the title of a group names its list */
const id = useId()
/** the links, in two groups. The backend serves no licence: these links lead to the texts of the repository */
const GROUPS = [
  {
    title: 'about.help',
    links: [
      { to: USER_GUIDE, label: 'userGuide', hint: 'about.guideHint' },
      { to: external(`${REPOSITORY}/issues`), label: 'about.issues', hint: 'about.issuesHint' },
    ],
  },
  {
    title: 'about.sources',
    links: [
      { to: external(`${REPOSITORY}/blob/main/LICENSE`), label: 'about.license', hint: 'about.licenseHint' },
      {
        to: external(`${REPOSITORY}#sources-and-licences`),
        label: 'about.thirdParty',
        hint: 'about.thirdPartyHint',
      },
      { to: external(REPOSITORY), label: 'about.repository', hint: 'about.repositoryHint' },
      { to: external(RELEASES), label: 'about.releases', hint: 'about.releasesHint' },
    ],
  },
] as const
</script>

<template>
  <PopWindow :title="t('about')" :width="540" @close="emit('close')">
    <header>
      <img class="logo" src="/favicon.svg" alt="" aria-hidden="true" />
      <h2 class="name app-name">D2R Save Manager</h2>
      <p v-if="store.status" class="version">{{ t('about.version', { version: store.status.version }) }}</p>
    </header>
    <div v-if="versionState" class="state" :class="versionState">
      <svg class="mark" viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="9" />
        <path :d="MARKS[versionState]" />
      </svg>
      <p class="said">
        <template v-if="newerRelease">{{ t('update.available', { version: newerRelease.version }) }}</template>
        <template v-else>{{ t(versionState === 'latest' ? 'about.latest' : 'about.unchecked') }}</template>
        <span v-if="hint" class="hint"
          >{{ ' ' }}{{ hint.before }}<a v-bind="external(RELEASES)">{{ t('about.releases') }}</a
          >{{ hint.after }}</span
        >
      </p>
      <a v-if="newerRelease" class="button primary" v-bind="external(newerRelease.url)">
        {{ t('update.download') }}
      </a>
    </div>
    <section v-for="(group, n) in GROUPS" :key="group.title">
      <h4 :id="`${id}-${n}`" class="section-title">{{ t(group.title) }}</h4>
      <ul class="links" :aria-labelledby="`${id}-${n}`">
        <li v-for="link in group.links" :key="link.label">
          <a v-bind="link.to">{{ t(link.label) }}<ExternalIcon v-if="'target' in link.to" class="external" /></a>
          <span class="where">{{ t(link.hint) }}</span>
        </li>
      </ul>
    </section>
    <template #foot>
      <!-- the focus goes into the window: Escape closes it at once -->
      <button type="button" autofocus @click="emit('close')">{{ t('close') }}</button>
    </template>
  </PopWindow>
</template>

<style scoped>
p {
  margin: 0;
}
/* the logo on the left, the name and the version on its right */
header {
  display: grid;
  grid-template-columns: 64px minmax(0, 1fr);
  align-items: center;
  gap: 4px 16px;
}
.logo {
  grid-row: 1 / span 2;
  width: 64px;
  height: 64px;
  display: block;
}
.name {
  align-self: end;
  font-size: 21px;
  letter-spacing: 0.06em;
  color: var(--gold-pale);
}
.version {
  align-self: start;
  font-size: 17px;
  font-weight: 600;
}
/* state of the version: quiet, except a newer one, in the turquoise of the notice (UpdateBanner) */
.state {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  border: 1px solid var(--border);
  background: var(--panel-2);
}
.mark {
  flex: none;
  width: 18px;
  height: 18px;
  fill: none;
  stroke: var(--muted);
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.latest .mark {
  stroke: var(--ok);
}
.said {
  flex: 1;
  min-width: 0;
}
.unchecked .said {
  color: var(--muted);
}
.hint {
  display: block;
  font-size: 12.5px;
  color: var(--muted);
}
.newer {
  border-color: #1d5b61;
  background: #0f3236;
  box-shadow: inset 3px 0 0 #5fd6cc;
}
.newer .mark {
  stroke: #5fd6cc;
}
.newer .said {
  color: #d4f7f3;
}
.newer .hint {
  color: #8fe3dc;
}
/* the main button keeps its text on one line */
.newer .primary {
  flex: none;
}
a:not(.button) {
  color: var(--gold-pale);
  text-decoration-color: var(--gold-deep);
  text-underline-offset: 3px;
}
a:not(.button):is(:hover, :focus-visible) {
  color: var(--gold);
  text-decoration-color: currentColor;
}
.newer .hint a {
  color: inherit;
  text-decoration-color: currentColor;
}
.section-title {
  margin-bottom: 2px;
}
/* one link per line, where it leads at the right end */
.links {
  margin: 0;
  padding: 0;
  list-style: none;
}
.links li {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  padding: 6px 2px;
}
.links li + li {
  border-top: 1px solid var(--border);
}
.external {
  margin-left: 6px;
}
.where {
  font-size: 12.5px;
  text-align: right;
  color: var(--muted);
}
</style>
