<script setup lang="ts">
import ButtonIcon from './ButtonIcon.vue'

/**
 * Button that goes back to what was shown before (the summary, every backup, every list): the arrow with two right
 * angles, then its text (slot). The parent listens to its `click`, and places it with a class. A button that closes,
 * undoes or turns a page does not use it.
 */
</script>

<template>
  <button type="button" class="back small">
    <ButtonIcon name="back" />
    <slot />
  </button>
</template>

<style scoped>
/* a little smaller and closer to its text than the other icons */
.back {
  gap: 7px;
}
.back .button-icon {
  width: 15px;
  height: 15px;
}
</style>
