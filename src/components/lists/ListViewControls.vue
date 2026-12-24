<script setup lang="ts">
import { ref } from "vue";
import { useRouter } from "vue-router";

import type { Group, ListName, Sort, View } from "@/api/types";
import FilterChips from "@/components/lists/FilterChips.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import PRismNameDialog from "@/components/ui/PRismNameDialog.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import { GROUP_LABELS, listName, SORT_LABELS } from "@/lib/lists";
import { isSort } from "@/lib/query";
import { useSettingsStore } from "@/stores/settings";
import { useToastStore } from "@/stores/toast";

const props = defineProps<{
  view: View | null;
  list: ListName;
  isView: boolean;
  isList: boolean;
  query: string;
  sort: Sort;
  group: Group;
}>();

const emit = defineEmits<{
  query: [value: string];
  sort: [value: Sort];
  group: [value: Group];
}>();

const router = useRouter();
const settings = useSettingsStore();
const toast = useToastStore();

const saveDialogOpen = ref(false);
const renameDialogOpen = ref(false);
const deleteDialogOpen = ref(false);

const sortOptions = Object.entries(SORT_LABELS).map(([value, label]) => ({
  value,
  label,
}));
const groupOptions = Object.entries(GROUP_LABELS).map(([value, label]) => ({
  value,
  label,
}));

function onSortChange(value: string): void {
  if (isSort(value)) emit("sort", value);
}

function onGroupChange(value: string): void {
  if (value === "none" || value === "repository") emit("group", value);
}

function makeViewId(): string {
  return `view-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
}

async function saveAsView(name: string): Promise<void> {
  const entry: View = {
    id: makeViewId(),
    name,
    list: props.list,
    query: props.query,
    group: props.group,
    sort: props.sort,
  };
  const saved = await settings.save({
    views: [...settings.settings.views.map((item) => ({ ...item })), entry],
  });
  if (saved) toast.show("View saved", { variant: "success" });
}

async function updateView(
  changes: Partial<Pick<View, "name" | "query" | "sort" | "group">>,
): Promise<boolean> {
  const target = props.view;
  if (target === null) return false;
  const views = settings.settings.views.map((item) =>
    item.id === target.id ? { ...item, ...changes } : { ...item },
  );
  return await settings.save({ views });
}

async function renameView(name: string): Promise<void> {
  if (await updateView({ name })) toast.show("View renamed", { variant: "success" });
}

async function updateCurrentView(): Promise<void> {
  const saved = await updateView({
    query: props.query,
    sort: props.sort,
    group: props.group,
  });
  if (saved) toast.show("View updated", { variant: "success" });
}

async function deleteView(): Promise<void> {
  const target = props.view;
  if (target === null) return;
  deleteDialogOpen.value = false;
  const views = settings.settings.views
    .filter((item) => item.id !== target.id)
    .map((item) => ({ ...item }));
  const saved = await settings.save({ views });
  if (saved) await router.push(`/list/${target.list}`);
}
</script>

<template>
  <FilterChips :query="props.query" @update:query="(value) => emit('query', value)" />
  <div class="list__toolbar-right">
    <label class="list__control">
      <span class="list__control-label">Sort</span>
      <PRismSelect
        :model-value="props.sort"
        :options="sortOptions"
        size="sm"
        aria-label="Sort pull requests"
        @update:model-value="onSortChange"
      />
    </label>
    <label class="list__control">
      <span class="list__control-label">Group</span>
      <PRismSelect
        :model-value="props.group"
        :options="groupOptions"
        size="sm"
        aria-label="Group pull requests"
        @update:model-value="onGroupChange"
      />
    </label>
    <template v-if="props.isView && props.view !== null">
      <PRismButton size="sm" @click="renameDialogOpen = true">Rename</PRismButton>
      <PRismButton size="sm" @click="updateCurrentView">Update</PRismButton>
      <PRismButton size="sm" variant="danger" @click="deleteDialogOpen = true">
        Delete
      </PRismButton>
    </template>
    <PRismButton v-else-if="props.isList" size="sm" @click="saveDialogOpen = true">
      Save as view
    </PRismButton>
  </div>

  <PRismNameDialog
    v-model:open="saveDialogOpen"
    title="Save as view"
    confirm-label="Save"
    :initial-name="listName(props.list)"
    description="Give this view a name so you can find it again."
    placeholder="View name"
    empty-error="Give the view a name."
    @submit="saveAsView"
  />
  <PRismNameDialog
    v-model:open="renameDialogOpen"
    title="Rename view"
    confirm-label="Rename"
    :initial-name="props.view?.name ?? ''"
    placeholder="View name"
    empty-error="Give the view a name."
    @submit="renameView"
  />
  <PRismConfirmDialog
    v-model:open="deleteDialogOpen"
    title="Delete view?"
    confirm-label="Delete"
    variant="danger"
    @confirm="deleteView"
  >
    <template #description>
      Delete {{ props.view?.name ?? "this view" }}? Its search and order will be lost.
    </template>
  </PRismConfirmDialog>
</template>

<style scoped>
.list__toolbar-right {
  margin-left: auto;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.list__control {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.list__control-label {
  font-size: var(--fs-10);
  color: var(--text-faint);
}
</style>
