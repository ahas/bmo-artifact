<template>
  <!-- The organisation screen's storage tab (docs/api.md, "Storage places"): where the documents of the people under
       the chosen link are kept, its own setting or following above with what that comes to, changed in a form, and
       what the units below may do with it, saved as it is chosen. -->
  <div class="flex flex-col gap-4">
    <div v-if="view === null && failure !== ''" class="flex flex-col items-end gap-3">
      <UAlert class="w-full" color="error" variant="subtle" :description="failure" />
      <UButton color="neutral" variant="subtle" icon="i-material-symbols-refresh" :label="$t('common.action.refresh')" :loading="reading" data-storage-retry @click="read" />
    </div>

    <SettingsGroup v-else data-storage>
      <ContentSkeleton v-if="view === null" :rows="2" list-class="flex flex-col divide-y divide-default" :label="$t('artifact.storage.loading')">
        <div class="flex items-center gap-4 py-3">
          <SkeletonBar class="h-5 w-1/3" />
          <SkeletonBar class="ms-auto h-8 w-32 shrink-0 rounded-md" />
        </div>
      </ContentSkeleton>

      <template v-else>
        <SettingsRow :label="$t('artifact.storage.place')" :description="placeLine" data-storage-place>
          <UButton color="neutral" variant="outline" :label="$t('artifact.storage.change')" :disabled="!view.writable" data-storage-change @click="editing = true" />
        </SettingsRow>
        <SettingsRow v-for="row in fieldRows" :key="row.key" :label="row.label" :data-storage-field="row.key">
          <!-- An id runs on with no space in it, so it breaks anywhere rather than running off a phone's side. -->
          <template #description>
            <span class="break-all text-sm text-muted">{{ row.value }}</span>
          </template>
        </SettingsRow>
        <SettingsRow :label="$t('artifact.storage.delegation')" :description="lockLine">
          <ChoiceSelect
            :model-value="view.delegation ?? undefined"
            :items="delegationItems"
            value-key="value"
            :loading="busy"
            :disabled="busy || !view.writable"
            :aria-label="$t('artifact.storage.delegation_aria')"
            data-storage-delegation
            @update:model-value="(value: unknown) => void delegate(value)"
          />
        </SettingsRow>
        <p v-if="failure !== ''" role="alert" class="break-words py-3 text-sm text-error" data-storage-failure>{{ failure }}</p>
      </template>
    </SettingsGroup>

    <ArtifactStorageDialog v-if="view !== null" v-model:open="editing" :link="props.link" :places="view.places" :own="own" @saved="read" />
  </div>
</template>

<script setup lang="ts">
import { useI18n } from "vue-i18n";

import { inFormAlone, fieldLabel, placeName, readStorage, storageFailure, unsetLine, writeStorageDelegation } from "../domain/storage";

import type { StorageValue } from "../domain/storage";
import type { ArtifactStorageView } from "../../shared/types";

const props = defineProps<{
  // The link of the chain chosen: `platform` or `unit:<id>`.
  link: string;
}>();

const { t } = useI18n();

const view = ref<ArtifactStorageView | null>(null);
const failure = ref("");
const reading = ref(false);
const busy = ref(false);
const editing = ref(false);

// A value as the screen reads it: an object naming its kind of place, or null.
function valueOf(value: unknown): StorageValue | null {
  return typeof (value as { place?: unknown } | null)?.place === "string" ? (value as StorageValue) : null;
}

const own = computed(() => valueOf(view.value?.own));
// The value read: the link's own, else what stands for it from above.
const shown = computed(() => own.value ?? valueOf(view.value?.stands));

const placeLine = computed(() => {
  if (view.value === null) return "";

  const name = placeName(t, shown.value?.place ?? null);

  return own.value === null ? t("artifact.storage.follows", { place: name }) : name;
});

const fieldRows = computed(() => {
  const value = shown.value;
  const place = view.value?.places.find((one) => one.name === value?.place);

  if (value === null || place === undefined) return [];

  return place.fields.filter((field) => !inFormAlone(value.place, field.key)).map((field) => ({
    key: field.key,
    label: fieldLabel(t, value.place, field.key),
    value: value[field.key] === undefined ? unsetLine(t, value.place, field.key) : String(value[field.key])
  }));
});

const delegationItems = computed(() => [
  { value: "inherit", label: props.link === "platform" ? t("artifact.storage.delegation_default") : t("artifact.storage.delegation_inherit") },
  { value: "allow", label: t("artifact.storage.delegation_allow") },
  { value: "lock", label: t("artifact.storage.delegation_lock") }
]);

// Who locks the link from above, where a lock does.
const lockLine = computed(() => {
  const lockedBy = view.value?.lockedBy ?? null;

  if (lockedBy === null) return "";
  if (lockedBy === "platform") return t("artifact.storage.locked_platform");

  const name = view.value?.lockerName ?? null;

  return name === null ? t("artifact.storage.locked_unit") : t("artifact.storage.locked_named", { name });
});

async function read(): Promise<void> {
  const link = props.link;

  reading.value = true;
  failure.value = "";

  try {
    const answer = await readStorage(link);

    if (link === props.link) view.value = answer;
  } catch (error) {
    if (link === props.link) {
      view.value = null;
      failure.value = storageFailure(t, error);
    }
  } finally {
    reading.value = false;
  }
}

async function delegate(chosen: unknown): Promise<void> {
  if (typeof chosen !== "string" || chosen === view.value?.delegation) return;

  busy.value = true;
  let refused = "";

  try {
    await writeStorageDelegation(props.link, chosen);
  } catch (error) {
    refused = storageFailure(t, error);
  } finally {
    busy.value = false;
  }

  await read();
  if (refused !== "") failure.value = refused;
}

onMounted(() =>
  watch(
    () => props.link,
    () => {
      view.value = null;
      void read();
    },
    { immediate: true }
  )
);
</script>
