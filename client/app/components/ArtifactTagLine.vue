<!-- The tags over the list, each pressed on and off; with none on, every document stands. One line, which slides
     sideways on its own where it runs over. -->
<template>
  <div role="group" :aria-label="$t('artifact.tag.filter')" class="flex shrink-0 gap-1 overflow-x-auto" data-tag-line>
    <UButton
      v-for="tag in props.tags"
      :key="tag.id"
      size="sm"
      class="shrink-0"
      :color="props.pressed.includes(tag.id) ? 'primary' : 'neutral'"
      :variant="props.pressed.includes(tag.id) ? 'soft' : 'ghost'"
      :aria-pressed="props.pressed.includes(tag.id)"
      :data-tooltip="tag.description || undefined"
      @click="emit('toggle', tag.id)"
    >
      <span class="size-2 shrink-0 rounded-full" :class="TAG_SWATCHES[tag.color]" aria-hidden="true" />
      {{ tag.name }}
    </UButton>
  </div>
</template>

<script setup lang="ts">
import { TAG_SWATCHES } from "../domain/tags";

import type { Tag } from "../domain/tags";

const props = defineProps<{ tags: Tag[]; pressed: readonly string[] }>();

const emit = defineEmits<{ toggle: [id: string] }>();
</script>
