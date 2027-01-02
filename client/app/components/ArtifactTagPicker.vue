<!-- The tags put on one document, ticked in its list and saved together (docs/artifact.md, 「Where a person reads
     it」): the reader's own, and those of each project linking the document, under the list's name. -->
<template>
  <SettingsDialog :key="openings" v-model:open="open" :title="$t('artifact.tag.title')" :description="props.document?.title" :dirty="changes">
    <ContentSkeleton v-if="linked === null && failed === ''" :label="$t('artifact.tag.loading')">
      <div class="flex flex-col gap-2">
        <SkeletonLine size="base" width="w-24" />
        <SkeletonLine size="base" width="w-32" />
      </div>
    </ContentSkeleton>

    <EmptyState v-else-if="groups.length === 0 && failed === ''" :text="$t('artifact.tag.none')" />

    <form v-else id="artifact-tag-form" class="flex min-w-0 flex-col gap-4" @submit.prevent="save">
      <div v-for="group in groups" :key="group.key" class="flex min-w-0 flex-col gap-2">
        <p class="text-sm break-words text-muted">{{ group.name }}</p>
        <UCheckbox
          v-for="tag in group.tags"
          :key="tag.id"
          :model-value="chosen.includes(tag.id)"
          :ui="{ wrapper: 'min-w-0 flex-1', label: 'flex min-w-0' }"
          @update:model-value="(on) => tick(tag.id, on === true)"
        >
          <template #label>
            <ArtifactTagChip :tag="tag" />
          </template>
        </UCheckbox>
      </div>
    </form>

    <p v-if="failed !== ''" role="alert" class="text-sm text-error">{{ failed }}</p>

    <template #footer="{ close }">
      <UButton :label="$t('common.action.cancel')" color="neutral" variant="ghost" @click="close()" />
      <UButton type="submit" form="artifact-tag-form" :label="$t('common.action.save')" :disabled="!changes.dirty.value" :loading="saving" />
    </template>
  </SettingsDialog>
</template>

<script setup lang="ts">
import { failureText } from "bmo-ui/app/domain/errors";
import { useOpenedWith } from "bmo-ui/app/domain/form-save";
import { useOpenings } from "bmo-ui/app/domain/openings";
import { useI18n } from "vue-i18n";

import { putTags, readLinkingProjects, tagChanges, tagIdsOf } from "../domain/tags";

import type { TagBook } from "../domain/tags";
import type { ArtifactDocument } from "../../shared/types";

const props = defineProps<{ book: TagBook | null; document: ArtifactDocument | null }>();

const open = defineModel<boolean>("open", { default: false });

const emit = defineEmits<{ saved: [document: ArtifactDocument] }>();

const { t } = useI18n();
const chosen = ref<string[]>([]);
const saving = ref(false);
const failed = ref("");
// The projects linking the document, null until they are read.
const linked = ref<string[] | null>(null);
const openings = useOpenings(() => open.value);
const changes = useOpenedWith(() => [...chosen.value].sort().join(","), { open });

const groups = computed(() => {
  const book = props.book;

  if (book === null || linked.value === null) return [];

  return [
    { key: "", name: t("artifact.tag.own"), tags: book.own },
    ...book.projects.filter((one) => linked.value!.includes(one.project)).map((one) => ({ key: one.project, name: one.name, tags: one.tags }))
  ].filter((group) => group.tags.length > 0);
});
const offered = computed(() => groups.value.flatMap((group) => group.tags));

let generation = 0;

watch(
  open,
  async (now) => {
    const document = props.document;
    const mine = ++generation;

    if (!now || document === null) return;

    chosen.value = tagIdsOf(document);
    failed.value = "";
    linked.value = null;

    try {
      const projects = await readLinkingProjects(document.id);

      if (mine === generation) linked.value = projects;
    } catch (error) {
      if (mine === generation) failed.value = failureText(error, t("artifact.tag.read_failed"));
    }
  },
  { immediate: true }
);

function tick(id: string, on: boolean): void {
  chosen.value = on ? [...chosen.value, id] : chosen.value.filter((one) => one !== id);
}

async function save(): Promise<void> {
  const document = props.document;

  if (document === null) return;

  saving.value = true;
  failed.value = "";
  try {
    const saved = await putTags(document.id, tagChanges(tagIdsOf(document), offered.value, chosen.value));

    open.value = false;
    emit("saved", saved);
  } catch (error) {
    failed.value = failureText(error, t("artifact.tag.save_failed"));
  } finally {
    saving.value = false;
  }
}
</script>
