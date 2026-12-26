<script setup lang="ts">
import { computed, type Component } from "vue";
import {
  ArrowDownToLine,
  AtSign,
  CircleCheck,
  CircleX,
  Eye,
  Hand,
  Hourglass,
  Lock,
  MessageSquare,
  Pencil,
  Reply,
  TriangleAlert,
  Users,
} from "@lucide/vue";

import type { AskIcon as AskIconName } from "@/lib/askIcons";

const props = defineProps<{
  name: AskIconName | "hourglass";
}>();

const ICONS: Record<AskIconName | "hourglass", Component> = {
  "at-sign": AtSign,
  reply: Reply,
  "message-square": MessageSquare,
  eye: Eye,
  pencil: Pencil,
  users: Users,
  hand: Hand,
  "circle-x": CircleX,
  "triangle-alert": TriangleAlert,
  "arrow-down-to-line": ArrowDownToLine,
  lock: Lock,
  "circle-check": CircleCheck,
  hourglass: Hourglass,
};

const icon = computed<Component>(() => ICONS[props.name]);
</script>

<template>
  <component :is="icon" class="icon" aria-hidden="true" />
</template>
