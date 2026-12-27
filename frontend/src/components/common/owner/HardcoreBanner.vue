<script setup lang="ts">
/**
 * Hardcore banner, as in the character list of the game: a red flag, wider at the top, with a torn bottom, and a white
 * skull in the middle. Vector drawing (no file of the game). The parent hangs it at its top right corner and sets its
 * size (width / height = 24 / 34).
 */
import { t } from '../../../i18n'
</script>

<template>
  <svg class="hc-banner" viewBox="0 0 24 34" role="img" :aria-label="t('hardcore')">
    <title>{{ t('hardcore') }}</title>
    <path
      class="flag"
      d="M0.8 0.6 H23.2 L21.2 26.5 L19.6 33.2 L16.6 28.6 L13.2 32.6 L10.2 28 L6.8 33.2 L4.6 28.3 L2.8 26.5 Z"
      fill="#d42a1c"
      stroke="#7d140c"
      stroke-width="1.2"
      stroke-linejoin="round"
    />
    <g class="skull">
      <!-- skull and jaw -->
      <circle cx="12" cy="12.6" r="5.8" fill="#f4ecdc" />
      <rect x="8.9" y="15.6" width="6.2" height="4.9" rx="1.2" fill="#f4ecdc" />
      <!-- eye sockets, nose, teeth -->
      <ellipse cx="9.8" cy="12.8" rx="1.65" ry="1.85" fill="#3b0d08" />
      <ellipse cx="14.2" cy="12.8" rx="1.65" ry="1.85" fill="#3b0d08" />
      <path d="M12 14.9 L11.1 16.7 H12.9 Z" fill="#3b0d08" />
      <path d="M10.5 18 V20.3 M12 18 V20.3 M13.5 18 V20.3" stroke="#3b0d08" stroke-width="0.7" />
    </g>
  </svg>
</template>
