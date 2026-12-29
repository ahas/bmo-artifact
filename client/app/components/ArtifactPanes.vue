<template>
  <!-- A document's body and the side beside it: two parts that scroll on their own with a boundary between them,
       and on a phone the side rises from the bottom edge over the text. -->
  <USplitter
    :id="props.id"
    :auto-save-id="props.autoSaveId"
    :items="items"
    :disabled="props.narrow"
    :ui="{ handle: props.narrow ? 'hidden' : SPLIT_HANDLE }"
    class="min-h-0 flex-1"
  >
    <template #body>
      <div ref="box" :class="['min-h-0 min-w-0 flex-1 overflow-y-auto', props.bodyClass]">
        <slot name="body" />
      </div>
    </template>

    <template #side>
      <div v-if="!props.narrow" class="min-h-0 min-w-0 flex-1 overflow-y-auto">
        <slot name="side" />
      </div>
    </template>
  </USplitter>

  <UDrawer v-if="props.narrow" v-model:open="sideOpen" :title="$t('artifact.title.references_count', { n: countText(props.references) })" :ui="FULL_SHEET">
    <template #body>
      <div class="min-h-0 flex-1 overflow-y-auto">
        <slot name="side" />
      </div>
    </template>
  </UDrawer>
</template>

<script setup lang="ts">
import { countText } from "bmo-ui/app/domain/numbers";
import { FULL_SHEET, SPLIT_HANDLE } from "bmo-ui/app/domain/side-parts";

import { useReadingPlace } from "../domain/reading-place";

import type { SplitterItem } from "@nuxt/ui";

interface Props {
  id: string;
  // The name the reader's own widths are kept under.
  autoSaveId: string;
  narrow: boolean;
  // How many pages the document refers to, which the drawer's title counts.
  references: number;
  bodyClass?: string;
}

const props = withDefaults(defineProps<Props>(), { bodyClass: "" });
// Whether the drawer holding the side stands open, where the screen is narrow.
const sideOpen = defineModel<boolean>("sideOpen", { required: true });

// Both parts stand at every width, so the body stays mounted across widths and the kept widths stay as they are.
const items = computed<SplitterItem[]>(() => [
  { slot: "body", minSize: 40, defaultSize: 72 },
  { slot: "side", minSize: 16, defaultSize: 28, class: props.narrow ? "hidden" : "" }
]);

useReadingPlace(useTemplateRef("box"));
</script>
