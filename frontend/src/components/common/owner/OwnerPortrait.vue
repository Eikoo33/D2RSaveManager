<script setup lang="ts">
import { CLASS_IMAGE, classColor } from '../../../classIcons'

/**
 * Portrait of the owner of an item, at the left of the band of its card (`ItemCardColumn`): the image of the class, or
 * the first two letters of its name, in a frame of its colour; a chest for a shared stash (`stash`). While the class is
 * not known (`classId` null), the frame is empty and keeps its place. Decorative: the owner and its class are written
 * beside it.
 */
defineProps<{ stash?: boolean; classId: number | null; className: string | null }>()
</script>

<template>
  <svg v-if="stash" class="owner-portrait chest" viewBox="0 0 64 84" aria-hidden="true">
    <!-- lid, body, bands, lock -->
    <path d="M12 40 V34 Q12 24 22 24 H42 Q52 24 52 34 V40 Z" />
    <path d="M10 40 H54 V62 H10 Z" />
    <path d="M20 24.3 V40 M44 24.3 V40 M20 45 V62 M44 45 V62 M10 45 H28 M36 45 H54" />
    <path class="lock" d="M28 37 H36 V49 H28 Z M32 42 V45" />
  </svg>
  <img
    v-else-if="classId != null && CLASS_IMAGE[classId]"
    class="owner-portrait"
    :src="CLASS_IMAGE[classId]"
    alt=""
    draggable="false"
    :style="{ borderColor: classColor(classId) }"
  />
  <span
    v-else-if="classId != null"
    class="owner-portrait"
    aria-hidden="true"
    :style="{ borderColor: classColor(classId), color: classColor(classId) }"
  >
    {{ className!.slice(0, 2) }}
  </span>
  <span v-else class="owner-portrait" aria-hidden="true" />
</template>

<style scoped>
.owner-portrait {
  box-sizing: border-box;
  flex: none;
  width: 64px;
  height: 84px;
  border: 1px solid var(--gold-deep);
  background: var(--black);
  object-fit: cover;
  object-position: 50% 15%;
}
span.owner-portrait {
  display: grid;
  place-items: center;
  font-size: 20px;
  font-weight: 700;
}
.chest {
  fill: none;
  stroke: var(--gold);
  stroke-width: 1.8;
  stroke-linejoin: round;
}
.chest .lock {
  fill: var(--black);
}
/* narrow card (a floating one, or beside a list in a narrow window): its lines keep their room. The width is the one
   inside the padding of the band */
@container item-band (width <= 290px) {
  .owner-portrait {
    width: 52px;
    height: 68px;
  }
}
</style>
