<script setup lang="ts">
import { computed, nextTick, ref } from "vue";
import { useRouter } from "vue-router";
import { Pencil, Trash2 } from "@lucide/vue";

import type { Group, ListName, Sort, View } from "@/api/types";
import FilterChips from "@/components/lists/FilterChips.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismConfirmDialog from "@/components/ui/PRismConfirmDialog.vue";
import PRismIconButton from "@/components/ui/PRismIconButton.vue";
import PRismNameDialog from "@/components/ui/PRismNameDialog.vue";
import PRismSelect from "@/components/ui/PRismSelect.vue";
import { activePageLink, moveFocus } from "@/lib/focus";
import {
  DEFAULT_LIST_STATE,
  GROUP_LABELS,
  listName,
  listStateDiffers,
  SIDEBAR_LISTS,
  SORT_LABELS,
} from "@/lib/lists";
import { isSort } from "@/lib/query";
import { useSettingsStore } from "@/stores/settings";
import { useToastStore } from "@/stores/toast";

const props = defineProps<{
  /** The saved view that's open, or null on a list. */
  view: View | null;
  list: ListName;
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
const viewActions = ref<HTMLElement | null>(null);

const sortOptions = Object.entries(SORT_LABELS).map(([value, label]) => ({
  value,
  label,
}));
const groupOptions = Object.entries(GROUP_LABELS).map(([value, label]) => ({
  value,
  label,
}));

const differs = computed<boolean>(() =>
  listStateDiffers(props.view ?? DEFAULT_LIST_STATE, props),
);

function onSortChange(value: string): void {
  if (isSort(value)) emit("sort", value);
}

function onGroupChange(value: string): void {
  if (value === "none" || value === "repository") emit("group", value);
}

function makeViewId(): string {
  return `view-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
}

function checkName(name: string): string {
  if (name === "") return "Give the view a name.";
  const others = settings.settings.views.filter((item) => item.id !== props.view?.id);
  const taken = [...SIDEBAR_LISTS.map(listName), ...others.map((item) => item.name)];
  return taken.some((item) => item.toLowerCase() === name.toLowerCase())
    ? "The sidebar already has this name."
    : "";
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
  if (!saved) return;
  toast.show("View saved", { variant: "success" });
  await router.push(`/view/${entry.id}`);
  await nextTick();
  moveFocus(activePageLink());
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
  if (!saved) return;
  toast.show("View updated", { variant: "success" });
  moveFocus(viewActions.value?.querySelector("button"));
}

/** Leaves the view first, so that its page never says that it doesn't exist. */
async function deleteView(): Promise<void> {
  const target = props.view;
  if (target === null) return;
  deleteDialogOpen.value = false;
  const inSidebar = SIDEBAR_LISTS.some((list) => list === target.list);
  await router.push(inSidebar ? `/list/${target.list}` : "/");
  await nextTick();
  moveFocus(activePageLink());
  const views = settings.settings.views
    .filter((item) => item.id !== target.id)
    .map((item) => ({ ...item }));
  if (await settings.save({ views })) toast.show("View deleted", { variant: "success" });
}
</script>

<template>
  <FilterChips :query="props.query" @update:query="(value) => emit('query', value)" />
  <div class="list__toolbar-right">
    <template v-if="differs">
      <PRismButton v-if="props.view !== null" size="sm" @click="updateCurrentView">
        Update view
      </PRismButton>
      <PRismButton v-else size="sm" @click="saveDialogOpen = true">Save as view</PRismButton>
    </template>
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
    <div
      v-if="props.view !== null"
      ref="viewActions"
      class="list__toolbar-icons"
    >
      <PRismIconButton
        label="Rename view"
        size="sm"
        quiet
        @click="renameDialogOpen = true"
      >
        <Pencil class="icon icon--sm" aria-hidden="true" />
      </PRismIconButton>
      <PRismIconButton
        label="Delete view"
        size="sm"
        quiet
        @click="deleteDialogOpen = true"
      >
        <Trash2 class="icon icon--sm" aria-hidden="true" />
      </PRismIconButton>
    </div>
  </div>

  <PRismNameDialog
    v-model:open="saveDialogOpen"
    title="Save as view"
    confirm-label="Save"
    initial-name=""
    description="Give this view a name so you can find it again."
    placeholder="View name"
    :check="checkName"
    @submit="saveAsView"
  />
  <PRismNameDialog
    v-model:open="renameDialogOpen"
    title="Rename view"
    confirm-label="Rename"
    :initial-name="props.view?.name ?? ''"
    placeholder="View name"
    :check="checkName"
    @submit="renameView"
  />
  <PRismConfirmDialog
    v-model:open="deleteDialogOpen"
    :title="`Delete ${props.view?.name ?? 'this view'}?`"
    confirm-label="Delete"
    variant="danger"
    @confirm="deleteView"
  >
    <template #description>Its search and order will be lost.</template>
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

.list__toolbar-icons {
  display: inline-flex;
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

@container list (width < 780px) {
  .list__control-label {
    display: none;
  }
}
</style>
