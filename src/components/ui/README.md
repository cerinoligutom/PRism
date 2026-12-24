# UI primitives

This is the **third layer** of PRism's component stack - typed Vue wrappers around the CSS primitives in [`../../assets/styles/primitives.css`](../../assets/styles/primitives.css) and Reka UI's headless behaviour primitives.

See the "Components - three-layer primitives stack" section in [`CLAUDE.md`](../../../CLAUDE.md) for the rule.

## What lives here

Components named `PRism*` (e.g. `PRismButton.vue`, `PRismLabel.vue`, `PRismDialog.vue`) that wrap the lower layers with:

- A typed `<script setup lang="ts">` API using `defineProps<{ variant?: ... }>()`.
- Explicit union types for variants (`"default" | "primary" | "ghost"`), not `string`.
- `withDefaults` for default values.
- Where applicable, a `to` / `href` prop that switches the rendered element so call sites stay flat.

## What does NOT live here

- App-level components (`AppShell`, `AppSidebar`, `SyncStatus`) - they sit in the other folders of `src/components/`.
- View components - they live in `src/views/`.
- One-off layout helpers used by exactly one parent - those are scoped CSS inside the parent.

## When to add a primitive

When the same pattern is about to appear in **three** places. Two is borderline; one is premature. The point is centralising shared behaviour, not pre-building every conceivable component.

Concrete trigger: you're about to copy-paste `class="btn btn-primary btn-lg"` for a third time, or you're adding a third `RouterLink` styled as a button. Extract the primitive in the same PR as the third call site.

## Shared components and props

- `PRismField` (`label`, `help`, `error`) - a labelled field in a dialog or form; the error replaces the help and has `role="alert"`, and its slot hands out `id`, `describedBy` and `invalid` for the input inside.
- `PRismSearch` (`modelValue`, `placeholder`, `hint`) - the one search field; pass `hint` for the key that focuses it, and it shows the quiet clear button once there is text. Esc leaves it. Exposes `focus()` and `blur()`.
- `PRismProgress` (`value`, `max`, `label`, `tone`) - a 4px progress bar; use `tone="accent"` for loading and `"ok"` or `"warning"` for an allowance.
- `PRismEmpty` (`title`, `text`) - the empty state in the middle of a page; put at most one default button in its slot.
- `PRismButton` `quiet` - a ghost button that stays faint until pointed at; use it for repeated icon buttons in rows, heads, toolbars and popovers.
- `PRismButton` `busy` - for an action that is running: it turns an icon in front of the text, ignores clicks and is paler, but keeps the focus, which `disabled` would drop.
- `PRismIconButton` `quiet` - the same faint look for a 24 or 28px icon button; its `label` is its tooltip and accessible name.
- `PRismSelect` `size="sm"` - a 24px select for toolbars, settings rows and popovers; leave the default 28px beside a text field or in a page head.
- `PRismSegmented` `size="sm"` - a 24px segmented control for toolbars, settings rows and popovers; leave the default 28px in a page head. Its options have labels only, no icons.
- `PRismCallout` `icon` - replaces the variant's own icon (`Info`, `TriangleAlert` or `CircleAlert`); use it when a problem has an icon of its own, such as a sync problem from `lib/syncProblems.ts`.
- `PRismDialog` - starts on its first field when it has one, otherwise on the first button of its footer; its Close button is a labelled icon button.
- `PRismConfirmDialog` `error` - shows a danger callout with `role="alert"` above the buttons when the action fails.
- `PRismConfirmDialog` `busy` - passes `busy` to the confirm button while the action runs.
- `PRismNameDialog` (`title`, `confirmLabel`, `initialName`, `help`, `check`) - a confirm dialog with one field for a name. `check` says what is wrong with a name; without it every name is allowed, also an empty one.
- `PRismInput` - has no `size` or `mono`: its field is always 28px, and monospace belongs to code and not to an input.
- `.text-button` (in `primitives.css`) - a quiet inline button that shows more text or more lines, 12/500 and underlined on hover; links in the accent colour jump to another place instead.
- `.icon--spin` (in `primitives.css`) - turns an icon once every 1.1s for a waiting state; reduced motion stops it.
