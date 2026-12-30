<script setup lang="ts">
import { BIN_ICON } from '../../sharedIcons'

// Bin of the buttons that delete something (favourite list, dated backup), in the colour of its button.
</script>

<template>
  <svg
    viewBox="0 0 16 16"
    fill="none"
    stroke="currentColor"
    stroke-width="1.5"
    stroke-linecap="round"
    aria-hidden="true"
  >
    <path :d="BIN_ICON" />
  </svg>
</template>
