<!-- A tag a document carries: its colour as a dot before its name. -->
<template>
  <UBadge color="neutral" variant="subtle" size="sm" class="max-w-full min-w-0" data-document-tag>
    <span class="size-2 shrink-0 rounded-full" :class="TAG_SWATCHES[props.tag.color]" aria-hidden="true" />
    <span class="truncate">{{ props.tag.name }}</span>
  </UBadge>
</template>

<script setup lang="ts">
import { TAG_SWATCHES } from "../domain/tags";

import type { Tag } from "../domain/tags";

const props = defineProps<{ tag: Tag }>();
</script>
