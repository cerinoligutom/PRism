<script setup lang="ts">
import { computed } from "vue";
import { RouterLink } from "vue-router";
import { LoaderCircle } from "@lucide/vue";

type ButtonVariant = "default" | "primary" | "ghost" | "danger";
type ButtonSize = "sm" | "md" | "lg";

interface Props {
  variant?: ButtonVariant;
  size?: ButtonSize;
  /** A ghost button that stays faint until you point at it. */
  quiet?: boolean;
  /** Renders as a square icon-only button. */
  icon?: boolean;
  /** Internal route - renders as `<RouterLink>`. Takes precedence over `href`. */
  to?: string;
  /** External URL - renders as `<a>`. */
  href?: string;
  /** Native button type when rendering as `<button>`. */
  type?: "button" | "submit" | "reset";
  disabled?: boolean;
  /** At work: turns an icon, ignores clicks and, unlike a disabled one, keeps the focus. */
  busy?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  variant: "default",
  size: "md",
  type: "button",
});

const classes = computed(() => [
  "btn",
  props.variant === "primary" && "btn-primary",
  props.variant === "ghost" && "btn-ghost",
  props.variant === "danger" && "btn-danger",
  props.quiet && "btn-quiet",
  props.size === "sm" && "btn-sm",
  props.size === "lg" && "btn-lg",
  props.icon && "btn-icon",
]);

function swallow(event: MouseEvent): void {
  event.preventDefault();
  event.stopImmediatePropagation();
}
</script>

<template>
  <RouterLink v-if="to" :to="to" :class="classes">
    <slot />
  </RouterLink>
  <a v-else-if="href" :href="href" :class="classes">
    <slot />
  </a>
  <button
    v-else
    :type="type"
    :disabled="disabled"
    :aria-disabled="busy || undefined"
    :aria-busy="busy || undefined"
    :class="classes"
    v-bind="busy ? { onClickCapture: swallow } : {}"
  >
    <LoaderCircle
      v-if="busy && !icon"
      class="icon icon--spin"
      :class="size === 'sm' ? 'icon--xs' : 'icon--sm'"
      aria-hidden="true"
    />
    <slot />
  </button>
</template>
