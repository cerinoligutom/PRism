import { onBeforeUnmount, onMounted, ref, type Ref } from "vue";

export type Theme = "system" | "light" | "dark";
type Shown = "light" | "dark";

/** setup.js reads it too, before the first paint. */
const KEY = "prism:website:theme";
/** How long the page waits for the pictures of the other theme, in milliseconds. */
const PICTURES_TIMEOUT = 300;

// One for the whole page: the header and the phone's menu show the same.
const theme = ref<Theme>("system");
let users = 0;

function asTheme(word: string | null | undefined): Theme {
  return word === "light" || word === "dark" ? word : "system";
}

/** What people see after a choice. Dark when the system doesn't say, as in the styles. */
function shown(choice: Theme): Shown {
  if (choice !== "system") return choice;
  return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
}

function onPage(): Shown {
  return shown(asTheme(document.documentElement.dataset.theme));
}

function remember(next: Theme): void {
  try {
    if (next === "system") localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, next);
  } catch {
    // This browser keeps nothing for websites; the choice holds until the page closes.
  }
}

/** Puts the latest choice on the page. A fade calls it later, when there may be a newer one. */
function apply(): void {
  if (theme.value === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = theme.value;
}

function canFade(): boolean {
  return (
    typeof ViewTransition !== "undefined" &&
    "types" in ViewTransition.prototype &&
    !window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

function change(): void {
  if (onPage() === shown(theme.value) || !canFade()) {
    apply();
    return;
  }
  const transition = document.startViewTransition({ update: apply, types: ["theme"] });
  transition.ready.catch(() => undefined); // the next one took over, or the tab is hidden
}

function onScreen(element: Element): boolean {
  const box = element.getBoundingClientRect();
  return box.height > 0 && box.bottom > 0 && box.top < window.innerHeight;
}

/** Loads a picture that's still hidden. A lazy one without a box wouldn't be. */
function decode(image: HTMLImageElement): Promise<void> {
  image.loading = "eager";
  return image.decode().catch(() => undefined);
}

async function waitForPictures(target: Shown): Promise<void> {
  const hidden = [...document.querySelectorAll(".shot")]
    .filter(onScreen)
    .flatMap((shot) => {
      const image = shot.querySelector<HTMLImageElement>(`.shot__image--${target}`);
      return image === null ? [] : [image];
    });
  await Promise.race([
    Promise.all(hidden.map(decode)),
    new Promise<void>((resolve) => setTimeout(resolve, PICTURES_TIMEOUT)),
  ]);
}

/** Keeps the choice, and changes the page after its pictures are ready. */
async function choose(next: Theme): Promise<void> {
  theme.value = next;
  remember(next);
  await waitForPictures(shown(next));
  change();
}

function onStorage(event: StorageEvent): void {
  if (event.key !== KEY && event.key !== null) return;
  theme.value = asTheme(event.newValue);
  apply();
}

function adopt(): void {
  theme.value = asTheme(document.documentElement.dataset.theme);
}

export function useTheme(): {
  theme: Readonly<Ref<Theme>>;
  choose: (next: Theme) => Promise<void>;
} {
  onMounted(() => {
    if (users === 0) {
      adopt();
      window.addEventListener("storage", onStorage);
    }
    users += 1;
  });
  onBeforeUnmount(() => {
    users -= 1;
    if (users === 0) window.removeEventListener("storage", onStorage);
  });
  return { theme, choose };
}
