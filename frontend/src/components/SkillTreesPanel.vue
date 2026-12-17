<script setup lang="ts">
import { computed, ref } from 'vue'
import type { ItemSkillLine, SkillCell, SkillTree, SkillTrees } from '../api'
import { t, tItem } from '../i18n'
import { skillIcon } from '../skillIcons'
import { skillKey } from '../skillKeys'
import StatSources from './StatSources.vue'

/**
 * Onglet Compétences de la fiche : les trois arbres de la classe côte à côte (passant à la ligne quand l'onglet est
 * étroit), chacun dans sa grille de 6 lignes × 3 colonnes comme dans le jeu, une flèche de chaque prérequis vers la
 * compétence, le choix du jeu d'armes au-dessus de leur bord droit ; sous chaque compétence son niveau pour le jeu
 * d'armes affiché (rien à 0, en bleu quand les objets le montent, dans un carré en pointillés quand il ne vient que
 * des objets), sa composition au survol ou au focus (`StatSources`, comme les statistiques). Sous les arbres, dans
 * un cadre comme le leur, les compétences données par les objets hors de la classe qui ont un niveau pour le jeu d'armes
 * affiché (le cadre disparaît quand aucune n'en a), chacune comme dans un arbre et son nom dessous ; une aura donnée
 * par un objet y figure aussi, à son niveau, la mention « Aura » sous son nom. Les textes de l'onglet suivent la langue
 * des objets (`tItem`, compositions comprises), sauf le choix du jeu d'armes et la mention « Aura », de l'interface.
 * L'icône d'une compétence est un bouton : il la choisit, détaillée dans la colonne de droite de la fiche
 * (`SkillDetails`). Le choix est une clé (`skillKey`) : une compétence et l'aura de même id se choisissent à part.
 */
const props = defineProps<{ skills: SkillTrees; selectedId?: string | null }>()
/** clé de la compétence choisie ; null quand on choisit de nouveau celle qui l'est déjà */
const emit = defineEmits<{ select: [key: string | null] }>()
const choose = (key: string) => emit('select', key === props.selectedId ? null : key)
/** jeu d'armes affiché (0 = I, 1 = II), partagé avec les autres onglets de la fiche */
const weaponSet = defineModel<number>('weaponSet', { required: true })

/**
 * grille d'un arbre, en pixels : colonnes de 64, lignes de 84, icône de 40 à 4 du haut de sa case. Une case occupe
 * 58 px (icône, écart de 2, carré du niveau de 16) : les 26 restants laissent voir la flèche vers la ligne suivante
 * (retour de l'utilisateur, 2026-12-15 : 72 trop serré, 96 trop étiré)
 */
const COLUMN = 64
const ROW = 84
const ICON = 40
const ICON_TOP = 4
const WIDTH = 3 * COLUMN
const HEIGHT = 6 * ROW

/** centre d'une icône : celui de sa colonne, à mi-hauteur de l'icône de sa ligne */
const centerX = (column: number) => (column - 0.5) * COLUMN
const centerY = (row: number) => (row - 1) * ROW + ICON_TOP + ICON / 2

/**
 * flèches d'un arbre : du centre de l'icône de chaque prérequis (le trait passe sous les icônes, il semble en sortir)
 * jusqu'au bord de celle de la compétence, là où le segment entre les deux centres entre dans son carré : sa pointe
 * reste visible. Le segment est ramené vers le centre d'arrivée dans le rapport demi-côté / plus grand écart. Une
 * flèche vers une compétence sans point investi est grisée (`inactive`, trait et pointe), même si les objets lui
 * donnent un niveau : sa couleur ne dépend pas du jeu d'armes affiché. Un prérequis absent de l'arbre ne donne pas
 * de flèche
 */
const arrows = (tree: SkillTree) =>
  tree.skills.flatMap((s) =>
    s.requires.flatMap((id) => {
      const from = tree.skills.find((p) => p.id === id)
      if (!from) return []
      const [x1, y1, x2, y2] = [centerX(from.column), centerY(from.row), centerX(s.column), centerY(s.row)]
      const ratio = ICON / 2 / Math.max(Math.abs(x1 - x2), Math.abs(y1 - y2))
      const inactive = !s.base
      return [{ key: `${id}-${s.id}`, x1, y1, x2: x2 + (x1 - x2) * ratio, y2: y2 + (y1 - y2) * ratio, inactive }]
    }),
  )

/** niveau survolé ou focalisé (clé de sa compétence) : sa composition est montrée */
const shown = ref<string | null>(null)
const hide = () => (shown.value = null)

/**
 * niveau du jeu d'armes affiché, vrai si les objets le montent au-dessus des points investis, et vrai s'il ne vient
 * que des objets (aucun point investi)
 */
const level = (s: SkillCell | ItemSkillLine) => s.levels[weaponSet.value]
const raised = (s: SkillCell) => level(s) > s.base
const fromItems = (s: SkillCell) => !s.base && raised(s)

/**
 * compétences des objets hors de la classe montrées : celles qui ont un niveau pour le jeu d'armes affiché (demande de
 * l'utilisateur, 2026-12-15 : une compétence donnée par un objet de l'autre jeu n'apparaît pas). Leur niveau ne vient
 * que des objets : chacune est montrée comme une compétence d'un arbre au niveau venu des seuls objets
 */
const itemSkills = computed(() => props.skills.itemSkills.filter((s) => level(s)))
</script>

<template>
  <div class="skill-trees">
    <!-- le choix du jeu d'armes et les arbres dans un bloc à la largeur des arbres : le choix reste au-dessus du bord
         droit des arbres de la première ligne, quelle que soit la largeur de l'onglet -->
    <div class="trees-block">
      <div class="swap">
        <button
          v-for="(label, i) in ['I', 'II']"
          :key="label"
          type="button"
          class="ghost small"
          :class="{ on: weaponSet === i }"
          :title="t('layout.weaponSet', { n: label })"
          @click="weaponSet = i"
        >
          {{ label }}
        </button>
      </div>
      <div class="trees">
        <section v-for="(tree, k) in skills.trees" :key="k" class="tree panel">
          <h4 class="panel-title">{{ tree.name }}</h4>
          <div class="grid" :style="{ width: `${WIDTH}px`, height: `${HEIGHT}px`, '--row': `${ROW}px` }">
            <!-- les flèches d'abord : les cases des compétences, positionnées, sont peintes par-dessus -->
            <svg class="arrows" :width="WIDTH" :height="HEIGHT" aria-hidden="true">
              <defs>
                <!-- pointes de flèche, normale et grisée, une paire par arbre (identifiants uniques dans la page) -->
                <marker
                  v-for="suffix in ['', '-inactive']"
                  :id="`skill-arrow-${k}${suffix}`"
                  :key="suffix"
                  :class="{ inactive: suffix }"
                  viewBox="0 0 8 8"
                  refX="8"
                  refY="4"
                  markerWidth="6"
                  markerHeight="6"
                  orient="auto"
                >
                  <path d="M0,0 L8,4 L0,8 z" />
                </marker>
              </defs>
              <line
                v-for="a in arrows(tree)"
                :key="a.key"
                class="arrow"
                :class="{ inactive: a.inactive }"
                :x1="a.x1"
                :y1="a.y1"
                :x2="a.x2"
                :y2="a.y2"
                :marker-end="`url(#skill-arrow-${k}${a.inactive ? '-inactive' : ''})`"
              />
            </svg>
            <div
              v-for="s in tree.skills"
              :key="s.id"
              class="skill"
              :class="{ unlearned: !level(s), 'from-items': fromItems(s), selected: skillKey(s) === selectedId }"
              :style="{ gridArea: `${s.row} / ${s.column}` }"
            >
              <button
                type="button"
                class="pick"
                :aria-pressed="skillKey(s) === selectedId"
                @click="choose(skillKey(s))"
              >
                <img
                  v-if="skillIcon(s.icon)"
                  class="skill-icon"
                  :src="skillIcon(s.icon)"
                  :alt="s.name"
                  :title="s.name"
                  draggable="false"
                />
                <span v-else class="skill-icon no-image">{{ s.name }}</span>
              </button>
              <span
                v-if="level(s)"
                class="level"
                :class="{ raised: raised(s), 'anchor-left': s.column === 1, 'anchor-right': s.column === 3 }"
                tabindex="0"
                @mouseenter="shown = `${k}-${s.id}`"
                @focus="shown = `${k}-${s.id}`"
                @mouseleave="hide"
                @blur="hide"
              >
                {{ level(s) }}
                <StatSources
                  v-if="shown === `${k}-${s.id}`"
                  :lines="s.sources[weaponSet]"
                  :total="level(s)"
                  item-texts
                />
              </span>
            </div>
          </div>
        </section>
      </div>
      <!-- compétences données par les objets hors de la classe, pour le jeu d'armes affiché : un cadre comme un arbre,
           chacune comme dans un arbre (icône, carré du niveau), son nom écrit dessous faute de place dans un arbre pour
           la reconnaître ; une aura d'un objet, la mention « Aura » sous son nom -->
      <section v-if="itemSkills.length" class="item-skills panel">
        <h4 class="panel-title">{{ tItem('skills.fromItems') }}</h4>
        <div class="cells">
          <div
            v-for="s in itemSkills"
            :key="skillKey(s)"
            class="skill item-skill from-items"
            :class="{ selected: skillKey(s) === selectedId, 'item-aura': s.aura }"
          >
            <button
              type="button"
              class="pick"
              :aria-pressed="skillKey(s) === selectedId"
              @click="choose(skillKey(s))"
            >
              <img
                v-if="skillIcon(s.icon)"
                class="skill-icon"
                :src="skillIcon(s.icon)"
                :alt="s.name"
                :title="s.name"
                draggable="false"
              />
              <span v-else class="skill-icon no-image">{{ s.name }}</span>
            </button>
            <span
              class="level raised"
              tabindex="0"
              @mouseenter="shown = skillKey(s)"
              @focus="shown = skillKey(s)"
              @mouseleave="hide"
              @blur="hide"
            >
              {{ level(s) }}
              <StatSources
                v-if="shown === skillKey(s)"
                :lines="s.sources[weaponSet]"
                :total="level(s)"
                item-texts
              />
            </span>
            <span class="name">{{ s.name }}</span>
            <span v-if="s.aura" class="aura faint">{{ t('skills.aura') }}</span>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.skill-trees {
  container: skill-trees / inline-size;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
/* bloc du choix du jeu d'armes et des arbres, à la largeur des arbres (retour de l'utilisateur, 2026-12-15 : le choix,
   au bord droit de l'onglet, était loin des arbres). Un bloc dont les arbres passent à la ligne prendrait toute la
   largeur de l'onglet : sa largeur est bornée à celle des arbres qui tiennent sur une ligne (arbre de 218 px : grille
   de 192, marges et cadre du panneau ; écart de 16) */
.trees-block {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: fit-content;
}
@container skill-trees (width < 686px) {
  .trees-block {
    max-width: 452px;
  }
}
@container skill-trees (width < 452px) {
  .trees-block {
    max-width: 218px;
  }
}
/* choix du jeu d'armes, comme sur la poupée de l'onglet Personnage, aligné à droite au-dessus des arbres */
.swap {
  display: flex;
  justify-content: flex-end;
  gap: 4px;
}
.swap button {
  padding: 1px 8px;
  font-size: 11px;
}
.swap button.on {
  border-color: var(--gold-dim);
  color: var(--gold);
}
/* trois arbres de largeur fixe (la grille du jeu), côte à côte, passant à la ligne quand l'onglet est étroit */
.trees {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 16px;
}
/* largeur de la grille (un titre plus long passe à la ligne) : celle que suppose la borne du bloc */
.tree {
  flex: none;
  width: min-content;
}
.tree .panel-title {
  text-align: center;
}
/* grille de 6 lignes × 3 colonnes ; les flèches dessous, dans un SVG de la taille de la grille : chaque trait part du
   centre de l'icône du prérequis, caché par elle (opaque), et s'arrête sur le bord de l'icône de la compétence */
.grid {
  position: relative;
  display: grid;
  grid-template-columns: repeat(3, 64px);
  grid-template-rows: repeat(6, var(--row)); /* hauteur de ligne donnée par ROW */
}
.arrows {
  position: absolute;
  inset: 0;
  pointer-events: none;
}
.arrow {
  stroke: var(--gold-dim);
  stroke-width: 2;
}
marker path {
  fill: var(--gold-dim);
}
/* flèche vers une compétence sans niveau pour le jeu d'armes affiché : grisée, sa pointe (second marqueur) aussi */
.arrow.inactive {
  stroke: var(--faint);
}
marker.inactive path {
  fill: var(--faint);
}
/* case d'une compétence : son icône à 4 px du haut, son niveau dessous */
.skill {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  padding-top: 4px;
}
/* icône carrée, coins arrondis comme dans le jeu ; sans image, le nom écrit dans le même cadre */
.skill-icon {
  width: 40px;
  height: 40px;
  flex: none;
  border: 1px solid var(--border);
  border-radius: 4px;
  background: var(--panel-2);
}
.no-image {
  display: grid;
  place-items: center;
  overflow: hidden;
  font-size: 9px;
  line-height: 1.1;
  text-align: center;
  color: var(--muted);
}
/* icône cliquable : un bouton sans cadre ni fond, l'icône faisant le visuel ;
   survolée, son cadre passe à l'or terni ; choisie (détaillée à droite), cadre d'or et halo, comme une quête choisie */
.pick {
  display: flex;
  padding: 0;
  border: 0;
  border-radius: 4px;
  background: none;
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
/* compétence sans niveau : estompée, comme dans le jeu, assombrie plutôt que transparente pour que les flèches
   restent cachées dessous */
.unlearned .skill-icon {
  filter: grayscale(0.7) brightness(0.45);
}
/* niveau venu des seuls objets, sans point investi (décision de l'utilisateur, 2026-12-15) : icône à demi estompée,
   entre l'icône normale et celle d'une compétence de niveau 0, et carré du niveau en pointillés */
.from-items .skill-icon {
  filter: grayscale(0.35) brightness(0.72);
}
/* niveau : couleur du texte, bleu quand les objets le montent (comme les statistiques) ; composition au survol */
.level {
  position: relative;
  font-size: 13px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: var(--text);
  cursor: help;
}
.raised {
  color: var(--blue);
}
/* niveau d'un arbre (décision de l'utilisateur, 2026-12-15) : petit carré aux couleurs de l'interface, opaque,
   cadré d'or terni, le nombre centré (bleu quand les objets le montent) ; peint par-dessus les flèches, qui passent
   derrière lui */
.skill .level {
  display: grid;
  place-items: center;
  min-width: 16px;
  height: 16px;
  padding: 0;
  border: 1px solid var(--gold-dim);
  border-radius: 3px;
  background: var(--panel-3);
  font-size: 11px;
  line-height: 1;
}
.from-items .level {
  border-style: dashed;
}
/* composition centrée sous le niveau ; ancrée à gauche dans la première colonne, à droite dans la dernière, pour
   rester dans l'onglet (sa colonne défile, elle couperait ce qui en dépasse) */
.level :deep(.sources) {
  right: auto;
  left: 50%;
  transform: translateX(-50%);
}
.level.anchor-left :deep(.sources) {
  left: 0;
  transform: none;
}
.level.anchor-right :deep(.sources) {
  left: auto;
  right: 0;
  transform: none;
}
/* compétences des objets hors de la classe : un cadre comme un arbre, à la largeur du bloc des arbres, ses cases de
   la taille de celles d'un arbre en rangées de 10, 6 ou 3 (la largeur d'une, deux ou trois rangées d'arbres). La
   composition est ancrée à gauche dans la première case d'une rangée, à droite dans la dernière, comme dans un arbre */
.item-skills .panel-title {
  text-align: center;
}
.cells {
  display: grid;
  grid-template-columns: repeat(10, 64px);
  row-gap: 8px;
}
@container skill-trees (width >= 686px) {
  .item-skill:nth-child(10n + 1) .level :deep(.sources) {
    left: 0;
    transform: none;
  }
  .item-skill:nth-child(10n) .level :deep(.sources) {
    left: auto;
    right: 0;
    transform: none;
  }
}
@container skill-trees (452px <= width < 686px) {
  .cells {
    grid-template-columns: repeat(6, 64px);
  }
  .item-skill:nth-child(6n + 1) .level :deep(.sources) {
    left: 0;
    transform: none;
  }
  .item-skill:nth-child(6n) .level :deep(.sources) {
    left: auto;
    right: 0;
    transform: none;
  }
}
@container skill-trees (width < 452px) {
  .cells {
    grid-template-columns: repeat(3, 64px);
  }
  .item-skill:nth-child(3n + 1) .level :deep(.sources) {
    left: 0;
    transform: none;
  }
  .item-skill:nth-child(3n) .level :deep(.sources) {
    left: auto;
    right: 0;
    transform: none;
  }
}
/* nom sous le carré du niveau, petit, à la largeur de la case */
.item-skill .name {
  max-width: 64px;
  font-size: 10px;
  line-height: 1.15;
  text-align: center;
  color: var(--muted);
  overflow-wrap: anywhere;
}
.item-skill.selected .name {
  color: var(--gold);
}
/* mention « Aura » d'une aura d'un objet, sous son nom : plus petite, estompée, en petites capitales */
.item-skill .aura {
  font-size: 9px;
  line-height: 1.1;
  font-variant: small-caps;
}
</style>
